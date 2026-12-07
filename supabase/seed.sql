-- Discordo — data contoh (opsional, untuk backend sungguhan).
-- Butuh user auth dulu; ganti :owner dengan uuid user kamu.
-- Cara cepat: daftar lewat aplikasi, lalu jalankan blok di bawah
-- dengan \set owner 'xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx'

-- Contoh memakai psql variable:
-- psql "$SUPABASE_DB_URL" -v owner="'<uuid>'" -f supabase/seed.sql

begin;

with s as (
  insert into public.servers (owner_id, name, accent_color, invite_code)
  values (:'owner', 'Discordo Rust HQ', '#6366F1', 'rusthq01')
  on conflict (invite_code) do update set name = excluded.name
  returning id
),
c as (
  insert into public.categories (server_id, name, position)
  select id, 'Text Channels', 0 from s
  union all
  select id, 'Voice Channels', 1 from s
  returning id, name, server_id
),
t as (
  insert into public.channels (server_id, category_id, name, kind, topic, position)
  select c.server_id, c.id, 'welcome', 'text', 'Baca dulu sebelum ngobrol 👋', 0 from c where c.name = 'Text Channels'
  union all
  select c.server_id, c.id, 'general', 'text', 'Obrolan bebas soal Rust, Dioxus, Tauri', 1 from c where c.name = 'Text Channels'
  union all
  select c.server_id, c.id, 'showcase', 'text', 'Pamer project Rust kamu', 2 from c where c.name = 'Text Channels'
  union all
  select c.server_id, c.id, 'General Voice', 'voice', null, 0 from c where c.name = 'Voice Channels'
  returning id, name
)
insert into public.messages (channel_id, author_id, content)
select t.id, :'owner',
       case t.name
         when 'welcome' then 'Selamat datang di **Discordo Rust HQ**! 🦀 Semua di sini ditulis pakai Rust.'
         when 'general' then 'Coba `dx serve --platform desktop` lalu bandingkan RAM-nya dengan Electron 😄'
         else '```rust\nfn main() { println!("hello from rust"); }\n```'
       end
from t
where t.name in ('welcome', 'general', 'showcase');

commit;
