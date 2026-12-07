-- Discordo — Supabase schema (PostgreSQL)
-- Jalankan di SQL Editor Supabase, sekali.

create extension if not exists "pgcrypto";

-- ============ 1. profiles ============
create table if not exists public.profiles (
  id          uuid primary key references auth.users on delete cascade,
  username    text unique not null check (char_length(username) between 2 and 32),
  display_name text,
  avatar_url  text,
  accent_color text default '#6366F1',
  status      text not null default 'online' check (status in ('online','idle','dnd','offline')),
  custom_status text,
  created_at  timestamptz not null default now(),
  updated_at  timestamptz not null default now()
);

-- ============ 2. servers ============
create table if not exists public.servers (
  id          uuid primary key default gen_random_uuid(),
  owner_id    uuid not null references public.profiles(id) on delete cascade,
  name        text not null check (char_length(name) between 2 and 64),
  icon_url    text,
  accent_color text default '#6366F1',
  invite_code text unique not null default substr(md5(gen_random_uuid()::text), 1, 8),
  created_at  timestamptz not null default now()
);

-- ============ 3. roles ============
create table if not exists public.roles (
  id          uuid primary key default gen_random_uuid(),
  server_id   uuid not null references public.servers(id) on delete cascade,
  name        text not null,
  color       text not null default '#99AAB5',
  position    int  not null default 0,
  permissions bigint not null default 0,
  is_default  boolean not null default false,
  created_at  timestamptz not null default now(),
  unique (server_id, name)
);

-- ============ 4. server_members ============
create table if not exists public.server_members (
  server_id  uuid not null references public.servers(id) on delete cascade,
  user_id    uuid not null references public.profiles(id) on delete cascade,
  nickname   text,
  joined_at  timestamptz not null default now(),
  primary key (server_id, user_id)
);

-- ============ 5. member_roles ============
create table if not exists public.member_roles (
  server_id  uuid not null,
  user_id    uuid not null,
  role_id    uuid not null references public.roles(id) on delete cascade,
  primary key (role_id, user_id),
  foreign key (server_id, user_id) references public.server_members(server_id, user_id) on delete cascade
);

-- ============ 6. categories ============
create table if not exists public.categories (
  id         uuid primary key default gen_random_uuid(),
  server_id  uuid not null references public.servers(id) on delete cascade,
  name       text not null,
  position   int not null default 0,
  created_at timestamptz not null default now()
);

-- ============ 7. channels ============
create table if not exists public.channels (
  id          uuid primary key default gen_random_uuid(),
  server_id   uuid not null references public.servers(id) on delete cascade,
  category_id uuid references public.categories(id) on delete set null,
  name        text not null check (char_length(name) between 1 and 64),
  kind        text not null default 'text' check (kind in ('text','voice','announcement')),
  topic       text,
  position    int not null default 0,
  is_private  boolean not null default false,
  created_at  timestamptz not null default now()
);

-- ============ 8. friendships ============
create table if not exists public.friendships (
  requester_id uuid not null references public.profiles(id) on delete cascade,
  addressee_id uuid not null references public.profiles(id) on delete cascade,
  status       text not null default 'pending' check (status in ('pending','accepted','blocked')),
  created_at   timestamptz not null default now(),
  primary key (requester_id, addressee_id),
  check (requester_id <> addressee_id)
);

-- ============ 9. dm_rooms ============
create table if not exists public.dm_rooms (
  id         uuid primary key default gen_random_uuid(),
  is_group   boolean not null default false,
  name       text,
  created_at timestamptz not null default now()
);

-- ============ 10. dm_participants ============
create table if not exists public.dm_participants (
  room_id uuid not null references public.dm_rooms(id) on delete cascade,
  user_id uuid not null references public.profiles(id) on delete cascade,
  primary key (room_id, user_id)
);

-- ============ 11. messages ============
create table if not exists public.messages (
  id          uuid primary key default gen_random_uuid(),
  channel_id  uuid references public.channels(id) on delete cascade,
  dm_room_id  uuid references public.dm_rooms(id) on delete cascade,
  author_id   uuid not null references public.profiles(id) on delete cascade,
  parent_id   uuid references public.messages(id) on delete cascade,
  content     text not null check (char_length(content) between 1 and 4000),
  attachments jsonb not null default '[]'::jsonb,
  edited_at   timestamptz,
  created_at  timestamptz not null default now(),
  check ((channel_id is null) <> (dm_room_id is null))
);
create index if not exists messages_channel_idx on public.messages (channel_id, created_at desc);
create index if not exists messages_dm_idx on public.messages (dm_room_id, created_at desc);
create index if not exists messages_parent_idx on public.messages (parent_id);

-- ============ 12. message_reactions ============
create table if not exists public.message_reactions (
  message_id uuid not null references public.messages(id) on delete cascade,
  user_id    uuid not null references public.profiles(id) on delete cascade,
  emoji      text not null,
  created_at timestamptz not null default now(),
  primary key (message_id, user_id, emoji)
);

-- ============ helper functions (SECURITY DEFINER → hindari rekursi RLS) ============
create or replace function public.is_server_member(p_server uuid)
returns boolean language sql security definer stable set search_path = public as $$
  select exists (
    select 1 from public.server_members m
    where m.server_id = p_server and m.user_id = auth.uid()
  );
$$;

create or replace function public.is_dm_participant(p_room uuid)
returns boolean language sql security definer stable set search_path = public as $$
  select exists (
    select 1 from public.dm_participants p
    where p.room_id = p_room and p.user_id = auth.uid()
  );
$$;

create or replace function public.can_read_channel(p_channel uuid)
returns boolean language sql security definer stable set search_path = public as $$
  select exists (
    select 1 from public.channels c
    where c.id = p_channel
      and (c.is_private = false or public.is_server_member(c.server_id))
  );
$$;

-- ============ auto profile on signup ============
create or replace function public.handle_new_user()
returns trigger language plpgsql security definer set search_path = public as $$
begin
  insert into public.profiles (id, username, display_name)
  values (
    new.id,
    coalesce(new.raw_user_meta_data->>'username', split_part(new.email, '@', 1)),
    coalesce(new.raw_user_meta_data->>'full_name', split_part(new.email, '@', 1))
  )
  on conflict (id) do nothing;
  return new;
end;
$$;

drop trigger if exists on_auth_user_created on auth.users;
create trigger on_auth_user_created
  after insert on auth.users
  for each row execute function public.handle_new_user();

-- ============ server owner auto-member + default role ============
create or replace function public.handle_new_server()
returns trigger language plpgsql security definer set search_path = public as $$
declare
  everyone uuid;
begin
  insert into public.server_members (server_id, user_id) values (new.id, new.owner_id)
  on conflict do nothing;

  insert into public.roles (server_id, name, color, position, permissions, is_default)
  values (new.id, 'Member', '#99AAB5', 0, 0, true)
  returning id into everyone;

  insert into public.member_roles (server_id, user_id, role_id)
  values (new.id, new.owner_id, everyone) on conflict do nothing;

  insert into public.categories (server_id, name, position)
  values (new.id, 'Text Channels', 0), (new.id, 'Voice Channels', 1);

  return new;
end;
$$;

drop trigger if exists on_server_created on public.servers;
create trigger on_server_created
  after insert on public.servers
  for each row execute function public.handle_new_server();

-- updated_at
create or replace function public.touch_updated_at()
returns trigger language plpgsql as $$
begin new.updated_at = now(); return new; end;
$$;

drop trigger if exists profiles_touch on public.profiles;
create trigger profiles_touch before update on public.profiles
  for each row execute function public.touch_updated_at();

-- ============ RLS ============
alter table public.profiles          enable row level security;
alter table public.servers           enable row level security;
alter table public.roles             enable row level security;
alter table public.server_members    enable row level security;
alter table public.member_roles      enable row level security;
alter table public.categories        enable row level security;
alter table public.channels          enable row level security;
alter table public.friendships       enable row level security;
alter table public.dm_rooms          enable row level security;
alter table public.dm_participants   enable row level security;
alter table public.messages          enable row level security;
alter table public.message_reactions enable row level security;

-- profiles
create policy "profiles readable by authenticated" on public.profiles
  for select to authenticated using (true);
create policy "profiles self update" on public.profiles
  for update to authenticated using (id = auth.uid()) with check (id = auth.uid());
create policy "profiles self insert" on public.profiles
  for insert to authenticated with check (id = auth.uid());

-- servers
create policy "servers readable to members" on public.servers
  for select to authenticated using (public.is_server_member(id) or owner_id = auth.uid());
create policy "servers insert own" on public.servers
  for insert to authenticated with check (owner_id = auth.uid());
create policy "servers update owner" on public.servers
  for update to authenticated using (owner_id = auth.uid()) with check (owner_id = auth.uid());
create policy "servers delete owner" on public.servers
  for delete to authenticated using (owner_id = auth.uid());

-- roles
create policy "roles read members" on public.roles
  for select to authenticated using (public.is_server_member(server_id));
create policy "roles write owner" on public.roles
  for all to authenticated using (
    exists (select 1 from public.servers s where s.id = server_id and s.owner_id = auth.uid())
  ) with check (
    exists (select 1 from public.servers s where s.id = server_id and s.owner_id = auth.uid())
  );

-- server_members
create policy "members read same server" on public.server_members
  for select to authenticated using (public.is_server_member(server_id));
create policy "members join self" on public.server_members
  for insert to authenticated with check (user_id = auth.uid());
create policy "members leave self" on public.server_members
  for delete to authenticated using (
    user_id = auth.uid()
    or exists (select 1 from public.servers s where s.id = server_id and s.owner_id = auth.uid())
  );

-- member_roles
create policy "member_roles read" on public.member_roles
  for select to authenticated using (public.is_server_member(server_id));
create policy "member_roles owner write" on public.member_roles
  for all to authenticated using (
    exists (select 1 from public.servers s where s.id = server_id and s.owner_id = auth.uid())
  ) with check (
    exists (select 1 from public.servers s where s.id = server_id and s.owner_id = auth.uid())
  );

-- categories
create policy "categories read" on public.categories
  for select to authenticated using (public.is_server_member(server_id));
create policy "categories owner write" on public.categories
  for all to authenticated using (
    exists (select 1 from public.servers s where s.id = server_id and s.owner_id = auth.uid())
  ) with check (
    exists (select 1 from public.servers s where s.id = server_id and s.owner_id = auth.uid())
  );

-- channels
create policy "channels read members" on public.channels
  for select to authenticated using (public.is_server_member(server_id));
create policy "channels owner write" on public.channels
  for all to authenticated using (
    exists (select 1 from public.servers s where s.id = server_id and s.owner_id = auth.uid())
  ) with check (
    exists (select 1 from public.servers s where s.id = server_id and s.owner_id = auth.uid())
  );

-- friendships
create policy "friendships read own" on public.friendships
  for select to authenticated using (requester_id = auth.uid() or addressee_id = auth.uid());
create policy "friendships insert own" on public.friendships
  for insert to authenticated with check (requester_id = auth.uid());
create policy "friendships update addressee" on public.friendships
  for update to authenticated using (addressee_id = auth.uid() or requester_id = auth.uid())
  with check (addressee_id = auth.uid() or requester_id = auth.uid());
create policy "friendships delete own" on public.friendships
  for delete to authenticated using (requester_id = auth.uid() or addressee_id = auth.uid());

-- dm_rooms
create policy "dm rooms read participants" on public.dm_rooms
  for select to authenticated using (public.is_dm_participant(id));
create policy "dm rooms insert authenticated" on public.dm_rooms
  for insert to authenticated with check (true);

-- dm_participants
create policy "dm participants read own rooms" on public.dm_participants
  for select to authenticated using (public.is_dm_participant(room_id));
create policy "dm participants insert self" on public.dm_participants
  for insert to authenticated with check (user_id = auth.uid() or public.is_dm_participant(room_id));

-- messages
create policy "messages read" on public.messages
  for select to authenticated using (
    (channel_id is not null and public.can_read_channel(channel_id))
    or (dm_room_id is not null and public.is_dm_participant(dm_room_id))
  );
create policy "messages insert own" on public.messages
  for insert to authenticated with check (
    author_id = auth.uid()
    and (
      (channel_id is not null and public.is_server_member((select server_id from public.channels where id = channel_id)))
      or (dm_room_id is not null and public.is_dm_participant(dm_room_id))
    )
  );
create policy "messages update own" on public.messages
  for update to authenticated using (author_id = auth.uid()) with check (author_id = auth.uid());
create policy "messages delete own" on public.messages
  for delete to authenticated using (author_id = auth.uid());

-- reactions
create policy "reactions read" on public.message_reactions
  for select to authenticated using (
    exists (
      select 1 from public.messages m
      where m.id = message_id
        and (
          (m.channel_id is not null and public.can_read_channel(m.channel_id))
          or (m.dm_room_id is not null and public.is_dm_participant(m.dm_room_id))
        )
    )
  );
create policy "reactions insert own" on public.message_reactions
  for insert to authenticated with check (user_id = auth.uid());
create policy "reactions delete own" on public.message_reactions
  for delete to authenticated using (user_id = auth.uid());

-- ============ Realtime ============
alter publication supabase_realtime add table public.messages;
alter publication supabase_realtime add table public.message_reactions;
alter publication supabase_realtime add table public.channels;

alter table public.messages replica identity full;
alter table public.message_reactions replica identity full;
alter table public.channels replica identity full;
