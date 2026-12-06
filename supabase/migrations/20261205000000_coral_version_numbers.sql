-- Numbers each bot's versions 1, 2, 3... so players see "reefer v3" instead of a database id that
-- every team shares. The ids stay the version's identity: saves still check against them.

alter table public.coral_bot_versions add column number integer;

update public.coral_bot_versions v
set number = numbered.n
from (
    select id, row_number() over (partition by bot_id order by id) as n
    from public.coral_bot_versions
) numbered
where numbered.id = v.id;

alter table public.coral_bot_versions alter column number set not null;
alter table public.coral_bot_versions
    add constraint coral_bot_versions_bot_number unique (bot_id, number);

-- Saves lock the bot first, so two versions of one bot never get the same number.
create function private.coral_number_version()
returns trigger
language plpgsql
set search_path = ''
as $$
begin
    select coalesce(max(v.number), 0) + 1 into new.number
    from public.coral_bot_versions v
    where v.bot_id = new.bot_id;
    return new;
end;
$$;

create trigger coral_number_version
before insert on public.coral_bot_versions
for each row execute function private.coral_number_version();

drop function public.coral_team_bots(uuid);
create function public.coral_team_bots(team uuid)
returns table (
    bot_id uuid,
    name text,
    version_id bigint,
    version_number integer,
    code text,
    saved_by_name text,
    saved_at timestamptz
)
language sql
stable
set search_path = ''
as $$
    select b.id, b.name, v.id, v.number, v.code,
        private.coral_saver_name(b.team_id, v.saved_by), v.created_at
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

drop function public.coral_bot_history(uuid);
create function public.coral_bot_history(target_bot uuid)
returns table (
    version_id bigint,
    version_number integer,
    note text,
    saved_by_name text,
    saved_at timestamptz
)
language sql
stable
set search_path = ''
as $$
    select v.id, v.number, v.note, private.coral_saver_name(b.team_id, v.saved_by), v.created_at
    from public.coral_bot_versions v
    join public.coral_bots b on b.id = v.bot_id
    where v.bot_id = target_bot
    order by v.id desc
    limit 30;
$$;

drop function public.coral_save_bot(uuid, bigint, text, text);
create function public.coral_save_bot(
    target_bot uuid,
    base_version bigint,
    source text,
    message text default null
)
returns table (version_id bigint, version_number integer, saved_at timestamptz)
language plpgsql
security definer
set search_path = ''
as $$
declare
    latest bigint;
begin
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
    returning id, number, created_at;
end;
$$;

drop function public.coral_create_bot(uuid, text, text);
create function public.coral_create_bot(team uuid, bot_name text, source text)
returns table (bot_id uuid, version_id bigint, version_number integer)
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
    return query select new_bot, new_version, 1;
end;
$$;

revoke execute on function public.coral_team_bots(uuid) from public, anon;
grant execute on function public.coral_team_bots(uuid) to authenticated;
revoke execute on function public.coral_bot_history(uuid) from public, anon;
grant execute on function public.coral_bot_history(uuid) to authenticated;
revoke execute on function public.coral_save_bot(uuid, bigint, text, text) from public, anon;
grant execute on function public.coral_save_bot(uuid, bigint, text, text) to authenticated;
revoke execute on function public.coral_create_bot(uuid, text, text) from public, anon;
grant execute on function public.coral_create_bot(uuid, text, text) to authenticated;
