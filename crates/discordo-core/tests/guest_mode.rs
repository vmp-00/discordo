//! Phase 1 acceptance: Guest Demo Mode + Optimistic UI + bot reply, lewat API
//! publik `discordo-core` saja (tanpa UI, tanpa jaringan, tanpa sleep).

use std::sync::{Arc, Mutex};

use discordo_core::client::{BOT_REPLY_AFTER_MS, SENT_AFTER_MS};
use discordo_core::models::MessageStatus;
use discordo_core::{mock_data, DiscordoClient, DiscordoError, Event, StateObserver};

#[derive(Default)]
struct Recorder {
    events: Mutex<Vec<Event>>,
}

impl StateObserver for Recorder {
    fn on_event(&self, event: &Event) {
        self.events.lock().expect("recorder").push(event.clone());
    }
}

impl Recorder {
    fn new_messages(&self) -> usize {
        self.events
            .lock()
            .expect("recorder")
            .iter()
            .filter(|e| matches!(e, Event::OnNewMessage(_)))
            .count()
    }

    fn statuses(&self) -> Vec<MessageStatus> {
        self.events
            .lock()
            .expect("recorder")
            .iter()
            .filter_map(|e| match e {
                Event::OnMessageStatus { status, .. } => Some(*status),
                _ => None,
            })
            .collect()
    }
}

fn client() -> (DiscordoClient, Arc<Recorder>) {
    let c = DiscordoClient::new_guest();
    let rec = Arc::new(Recorder::default());
    c.subscribe(rec.clone());
    (c, rec)
}

fn active_channel(c: &DiscordoClient) -> String {
    c.snapshot().active_channel
}

#[test]
fn guest_mode_seeds_three_servers_and_history() {
    let c = DiscordoClient::new_guest();
    let st = c.snapshot();
    assert_eq!(st.servers.len(), 3, "Guest Demo Mode = 3 server contoh");
    assert!(!st.active_channel.is_empty());
    assert!(!st.active_messages().is_empty(), "riwayat seed harus ada");
    assert_eq!(st.me.display_name, "Wildan");
}

#[test]
fn send_is_optimistic_sending() {
    let (c, rec) = client();
    let ch = active_channel(&c);
    let before = c.snapshot().messages_in(&ch).len();

    let id = c.send_message_at(&ch, "halo core", 1_000).expect("kirim");
    let st = c.snapshot();
    let msgs = st.messages_in(&ch);

    assert_eq!(msgs.len(), before + 1);
    let sent = msgs.iter().find(|m| m.id == id).expect("pesan ada");
    assert_eq!(sent.content, "halo core");
    assert_eq!(sent.status, MessageStatus::Sending);
    assert!(sent.pending(), "Optimistic UI: belum dikonfirmasi");
    assert_eq!(rec.new_messages(), 1, "observer dapat OnNewMessage");
}

#[test]
fn tick_confirms_sent_then_bot_replies() {
    let (c, rec) = client();
    let ch = active_channel(&c);
    let id = c.send_message_at(&ch, "tes bot", 10_000).expect("kirim");

    // Sebelum jatuh tempo: masih Sending, bot belum balas.
    c.tick(10_000 + SENT_AFTER_MS - 1);
    let mid = c.snapshot();
    assert_eq!(
        mid.messages_in(&ch).iter().find(|m| m.id == id).unwrap().status,
        MessageStatus::Sending
    );
    assert_eq!(rec.new_messages(), 1);

    // Lewat SENT_AFTER_MS: jadi Sent.
    c.tick(10_000 + SENT_AFTER_MS);
    let st = c.snapshot();
    assert_eq!(
        st.messages_in(&ch).iter().find(|m| m.id == id).unwrap().status,
        MessageStatus::Sent
    );
    assert_eq!(rec.statuses(), vec![MessageStatus::Sent]);
    assert_eq!(rec.new_messages(), 1, "bot belum membalas");

    // Lewat BOT_REPLY_AFTER_MS: bot muncul.
    c.tick(10_000 + BOT_REPLY_AFTER_MS);
    let st = c.snapshot();
    let bot = st
        .messages_in(&ch)
        .iter()
        .rev()
        .find(|m| m.author_id == "bot")
        .expect("balasan bot");
    assert_eq!(bot.author_name, "Discordo Bot");
    assert_eq!(bot.status, MessageStatus::Sent);
    assert!(
        mock_data::bot_replies().contains(&bot.content.as_str()),
        "isi balasan harus dari katalog demo"
    );
    assert_eq!(rec.new_messages(), 2);
    assert!(!st.typing, "indikator typing padam setelah balas");
}

#[test]
fn rejects_empty_and_unknown_channel() {
    let c = DiscordoClient::new_guest();
    let ch = active_channel(&c);
    let before = c.snapshot().messages_in(&ch).len();

    let empty = c.send_message_at(&ch, "   ", 1).expect_err("kosong ditolak");
    assert!(matches!(empty, DiscordoError::InvalidInput(_)));

    let unknown = c
        .send_message_at("c-tidak-ada", "hai", 1)
        .expect_err("channel asing ditolak");
    assert!(matches!(unknown, DiscordoError::NotFound(_)));

    assert_eq!(c.snapshot().messages_in(&ch).len(), before, "state tidak berubah");
}

#[test]
fn unsubscribe_stops_events() {
    let c = DiscordoClient::new_guest();
    let rec = Arc::new(Recorder::default());
    let sub = c.subscribe(rec.clone());
    let ch = active_channel(&c);

    c.send_message_at(&ch, "satu", 1_000).expect("kirim");
    assert_eq!(rec.new_messages(), 1);

    c.unsubscribe(sub);
    c.send_message_at(&ch, "dua", 2_000).expect("kirim");
    assert_eq!(rec.new_messages(), 1, "observer lama tidak dipanggil lagi");
}

#[test]
fn presence_update_reaches_observers() {
    use discordo_core::models::Presence;

    let (c, rec) = client();
    c.set_presence("u-2", Presence::Dnd);

    let st = c.snapshot();
    assert_eq!(
        st.members.iter().find(|m| m.id == "u-2").unwrap().status,
        Presence::Dnd
    );
    assert!(rec
        .events
        .lock()
        .unwrap()
        .iter()
        .any(|e| matches!(e, Event::OnPresenceUpdate { user_id, .. } if user_id == "u-2")));
}
