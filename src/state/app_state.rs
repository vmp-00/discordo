use dioxus::prelude::*;

// ---------- Theme ----------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    MidnightOled,
    Slate,
    SoftNord,
}

impl Theme {
    pub fn key(&self) -> &'static str {
        match self {
            Theme::MidnightOled => "oled",
            Theme::Slate => "slate",
            Theme::SoftNord => "nord",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Theme::MidnightOled => "Midnight OLED",
            Theme::Slate => "Slate",
            Theme::SoftNord => "Soft Nord",
        }
    }

    pub fn next(&self) -> Theme {
        match self {
            Theme::MidnightOled => Theme::Slate,
            Theme::Slate => Theme::SoftNord,
            Theme::SoftNord => Theme::MidnightOled,
        }
    }

    pub const ALL: [Theme; 3] = [
        Theme::Slate,
        Theme::MidnightOled,
        Theme::SoftNord,
    ];
}

// ---------- Global signals ----------
pub static THEME: GlobalSignal<Theme> = Signal::global(|| Theme::Slate);
pub static GUEST_MODE: GlobalSignal<bool> = Signal::global(|| true);
pub static AUTHED: GlobalSignal<bool> = Signal::global(|| false);

pub static ACTIVE_SERVER: GlobalSignal<usize> = Signal::global(|| 0);
pub static ACTIVE_CHANNEL: GlobalSignal<String> = Signal::global(|| "c-hq-general".to_string());
pub static ACTIVE_DM: GlobalSignal<Option<String>> = Signal::global(|| None);

pub static PALETTE_OPEN: GlobalSignal<bool> = Signal::global(|| false);
pub static SETTINGS_OPEN: GlobalSignal<bool> = Signal::global(|| false);
pub static AUTH_OPEN: GlobalSignal<bool> = Signal::global(|| false);
pub static CREATE_SERVER_OPEN: GlobalSignal<bool> = Signal::global(|| false);
pub static THREAD_OPEN: GlobalSignal<Option<String>> = Signal::global(|| None);

pub static DRAWER_LEFT: GlobalSignal<bool> = Signal::global(|| false);
pub static DRAWER_RIGHT: GlobalSignal<bool> = Signal::global(|| false);
pub static MEMBERS_VISIBLE: GlobalSignal<bool> = Signal::global(|| true);

pub static VOICE_JOINED: GlobalSignal<bool> = Signal::global(|| false);
pub static VOICE_MUTED: GlobalSignal<bool> = Signal::global(|| false);
pub static VOICE_DEAFENED: GlobalSignal<bool> = Signal::global(|| false);
pub static VOICE_CAMERA: GlobalSignal<bool> = Signal::global(|| false);
pub static VOICE_SCREEN: GlobalSignal<bool> = Signal::global(|| false);

pub static TOAST: GlobalSignal<Option<String>> = Signal::global(|| None);
pub static TYPING: GlobalSignal<bool> = Signal::global(|| false);

/// Setter untuk GlobalSignal (static tak bisa diambil `&mut`).
pub fn set_sig<T: 'static>(sig: &GlobalSignal<T>, value: T) {
    *sig.write() = value;
}

/// Tampilkan toast singkat (hilang otomatis setelah 2.2 detik).
pub fn toast(msg: impl Into<String>) {
    let msg = msg.into();
    set_sig(&TOAST,  Some(msg));
    spawn(async move {
        gloo_timers_sleep(2200).await;
        set_sig(&TOAST,  None);
    });
}

// Timer lintas-platform: tokio di native, gloo-timers di web.
#[cfg(not(target_arch = "wasm32"))]
async fn gloo_timers_sleep(ms: u64) {
    tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
}

#[cfg(target_arch = "wasm32")]
async fn gloo_timers_sleep(ms: u64) {
    // setTimeout sederhana lewat eval agar tidak menambah dependensi.
    let js = format!(
        "await new Promise(r => setTimeout(r, {ms}));",
        ms = ms
    );
    let _ = document::eval(&js).await;
}
