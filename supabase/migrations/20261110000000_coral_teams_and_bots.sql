-- Coral Clash teams, their members and their bots.
--
-- The tables share a Supabase project with other games, so every name starts with `coral_`.
-- Participants never create accounts: the game signs in anonymously, and joining a team with its
-- join code is what grants access. Row level security makes every table visible only to members
-- of the owning team. The organizer creates teams from the SQL editor:
--
--   select * from public.coral_create_team('Les Coraux');

create table public.coral_teams (
    id uuid primary key default gen_random_uuid(),
    name text not null unique check (char_length(name) between 1 and 60),
    join_code text not null unique,
    created_at timestamptz not null default now()
);

create table public.coral_team_members (
    team_id uuid not null references public.coral_teams (id) on delete cascade,
    user_id uuid not null references auth.users (id) on delete cascade,
    display_name text check (char_length(display_name) <= 40),
    joined_at timestamptz not null default now(),
    primary key (team_id, user_id)
);

create table public.coral_bots (
    id uuid primary key default gen_random_uuid(),
    team_id uuid not null references public.coral_teams (id) on delete cascade,
    name text not null check (char_length(name) between 1 and 60),
    created_at timestamptz not null default now(),
    unique (team_id, name)
);

-- Every save is a new row, so a team can always go back to an earlier version.
create table public.coral_bot_versions (
    id bigint generated always as identity primary key,
    bot_id uuid not null references public.coral_bots (id) on delete cascade,
    code text not null check (octet_length(code) <= 100000),
    note text check (char_length(note) <= 200),
    saved_by uuid default auth.uid() references auth.users (id) on delete set null,
    created_at timestamptz not null default now()
);

create index coral_bot_versions_bot_id on public.coral_bot_versions (bot_id, id desc);
create index coral_team_members_user_id on public.coral_team_members (user_id);

-- Helpers for the policies and the organizer, kept out of the API.
create schema if not exists private;
grant usage on schema private to authenticated;

create function private.coral_is_member(team uuid)
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
    select exists (
        select 1 from public.coral_team_members
        where team_id = team and user_id = auth.uid()
    );
$$;

revoke execute on function private.coral_is_member(uuid) from public;
grant execute on function private.coral_is_member(uuid) to authenticated;

-- 8 characters from an alphabet without look-alikes (no 0/O, 1/I/L), shown as XXXX-XXXX.
create function private.coral_new_join_code()
returns text
language plpgsql
volatile
set search_path = ''
as $$
declare
    alphabet constant text := 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
    bytes bytea := extensions.gen_random_bytes(8);
    code text := '';
begin
    for i in 0..7 loop
        code := code || substr(alphabet, 1 + get_byte(bytes, i) % length(alphabet), 1);
    end loop;
    return substr(code, 1, 4) || '-' || substr(code, 5, 4);
end;
$$;

revoke execute on function private.coral_new_join_code() from public;

alter table public.coral_teams enable row level security;
alter table public.coral_team_members enable row level security;
alter table public.coral_bots enable row level security;
alter table public.coral_bot_versions enable row level security;

-- Anonymous sessions use the `authenticated` role; signed-out visitors (`anon`) get nothing.
revoke all on public.coral_teams, public.coral_team_members, public.coral_bots,
    public.coral_bot_versions from anon;
revoke insert, update, delete on public.coral_teams from authenticated;
revoke insert, update on public.coral_team_members from authenticated;
grant update (display_name) on public.coral_team_members to authenticated;
-- Versions are written only through coral_save_bot and coral_create_bot, never changed.
revoke insert, update, delete on public.coral_bot_versions from authenticated;

create policy "members see their team"
on public.coral_teams for select to authenticated
using (private.coral_is_member(id));

create policy "members see their teammates"
on public.coral_team_members for select to authenticated
using (private.coral_is_member(team_id));

create policy "members rename themselves"
on public.coral_team_members for update to authenticated
using (user_id = auth.uid())
with check (user_id = auth.uid());

create policy "members can leave"
on public.coral_team_members for delete to authenticated
using (user_id = auth.uid());

create policy "members manage their team's bots"
on public.coral_bots for all to authenticated
using (private.coral_is_member(team_id))
with check (private.coral_is_member(team_id));

create policy "members read their team's bot versions"
on public.coral_bot_versions for select to authenticated
using (exists (
    select 1 from public.coral_bots b
    where b.id = bot_id and private.coral_is_member(b.team_id)
));

-- Join a team with its code. Returns the team, or raises if the code is wrong.
create function public.coral_join_team(code text, display_name text default null)
returns table (id uuid, name text)
language plpgsql
security definer
set search_path = ''
as $$
declare
    team public.coral_teams;
    wanted text := regexp_replace(upper(code), '[^A-Z0-9]', '', 'g');
begin
    if auth.uid() is null then
        raise exception 'sign in before joining a team' using errcode = '28000';
    end if;
    select * into team from public.coral_teams t
    where replace(t.join_code, '-', '') = wanted;
    if not found then
        raise exception 'no team has this join code' using errcode = 'PT404';
    end if;
    insert into public.coral_team_members (team_id, user_id, display_name)
    values (team.id, auth.uid(), left(coral_join_team.display_name, 40))
    on conflict (team_id, user_id) do update
        set display_name = coalesce(excluded.display_name, public.coral_team_members.display_name);
    return query select team.id, team.name;
end;
$$;

revoke execute on function public.coral_join_team(text, text) from public, anon;
grant execute on function public.coral_join_team(text, text) to authenticated;

-- The display name of whoever saved a version, as their team knows them.
create function private.coral_saver_name(team uuid, saver uuid)
returns text
language sql
stable
set search_path = ''
as $$
    select coalesce(
        (select display_name from public.coral_team_members
         where team_id = team and user_id = saver),
        'someone'
    );
$$;

grant execute on function private.coral_saver_name(uuid, uuid) to authenticated;

-- Every bot of a team with its latest version.
create function public.coral_team_bots(team uuid)
returns table (
    bot_id uuid,
    name text,
    version_id bigint,
    code text,
    saved_by_name text,
    saved_at timestamptz
)
language sql
stable
set search_path = ''
as $$
    select b.id, b.name, v.id, v.code, private.coral_saver_name(b.team_id, v.saved_by), v.created_at
    from public.coral_bots b
    left join lateral (
        select * from public.coral_bot_versions
        where bot_id = b.id
        order by id desc
        limit 1
    ) v on true
    where b.team_id = team
    order by b.name;
$$;

-- The latest versions of a bot, newest first, without their code.
create function public.coral_bot_history(target_bot uuid)
returns table (version_id bigint, note text, saved_by_name text, saved_at timestamptz)
language sql
stable
set search_path = ''
as $$
    select v.id, v.note, private.coral_saver_name(b.team_id, v.saved_by), v.created_at
    from public.coral_bot_versions v
    join public.coral_bots b on b.id = v.bot_id
    where v.bot_id = target_bot
    order by v.id desc
    limit 30;
$$;

-- Saves a new version of a bot. `base_version` is the version the code was edited from; if a
-- teammate saved a newer one in the meantime, nothing is saved and the call fails with HTTP 409
-- (SQLSTATE PT409), so nobody overwrites work they have not seen. Pass the latest version to
-- overwrite on purpose.
create function public.coral_save_bot(
    target_bot uuid,
    base_version bigint,
    source text,
    message text default null
)
returns table (version_id bigint, saved_at timestamptz)
language plpgsql
security definer
set search_path = ''
as $$
declare
    latest bigint;
begin
    -- Locking the bot makes two simultaneous saves take turns, so the second one sees the first.
    perform 1 from public.coral_bots b
    where b.id = target_bot and private.coral_is_member(b.team_id)
    for update;
    if not found then
        raise exception 'no such bot in your teams' using errcode = 'PT404';
    end if;
    select max(v.id) into latest from public.coral_bot_versions v where v.bot_id = target_bot;
    if latest is distinct from base_version then
        raise exception 'a teammate saved this bot since you loaded it'
            using errcode = 'PT409', detail = coalesce(latest::text, '');
    end if;
    return query
    insert into public.coral_bot_versions (bot_id, code, note, saved_by)
    values (target_bot, source, message, auth.uid())
    returning id, created_at;
end;
$$;

revoke execute on function public.coral_save_bot(uuid, bigint, text, text) from public, anon;
grant execute on function public.coral_save_bot(uuid, bigint, text, text) to authenticated;

-- Creates a bot in a team with its first version.
create function public.coral_create_bot(team uuid, bot_name text, source text)
returns table (bot_id uuid, version_id bigint)
language plpgsql
security definer
set search_path = ''
as $$
declare
    new_bot uuid;
    new_version bigint;
begin
    if not private.coral_is_member(team) then
        raise exception 'you are not in this team' using errcode = '42501';
    end if;
    insert into public.coral_bots (team_id, name) values (team, bot_name) returning id into new_bot;
    insert into public.coral_bot_versions (bot_id, code, note, saved_by)
    values (new_bot, source, 'created', auth.uid())
    returning id into new_version;
    return query select new_bot, new_version;
end;
$$;

revoke execute on function public.coral_create_bot(uuid, text, text) from public, anon;
grant execute on function public.coral_create_bot(uuid, text, text) to authenticated;
revoke execute on function public.coral_team_bots(uuid) from public, anon;
grant execute on function public.coral_team_bots(uuid) to authenticated;
revoke execute on function public.coral_bot_history(uuid) from public, anon;
grant execute on function public.coral_bot_history(uuid) to authenticated;

-- Organizer only (SQL editor or service role): create a team and get its join code.
create function public.coral_create_team(team_name text)
returns table (id uuid, name text, join_code text)
language sql
volatile
set search_path = ''
as $$
    insert into public.coral_teams (name, join_code)
    values (team_name, private.coral_new_join_code())
    returning id, name, join_code;
$$;

-- Organizer only: replace a leaked join code. Existing members keep their access.
create function public.coral_new_join_code(team_id uuid)
returns text
language sql
volatile
set search_path = ''
as $$
    update public.coral_teams set join_code = private.coral_new_join_code()
    where id = coral_new_join_code.team_id
    returning join_code;
$$;

revoke execute on function public.coral_create_team(text) from public, anon, authenticated;
revoke execute on function public.coral_new_join_code(uuid) from public, anon, authenticated;
