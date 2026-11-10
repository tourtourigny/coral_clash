-- Every team starts with its own copy of the three basic bots (Drifter, Brute, Pearl Diver), as
-- version 1 of three team bots it can then change. Generated from bots/ by
-- supabase/generate_default_bots.sh; do not edit by hand.
--
-- Running this file again updates the originals for teams created afterwards. Teams that already
-- exist get any of the three they are missing, and keep the copies they have.

create table if not exists private.coral_default_bots (
    name text primary key,
    code text not null,
    position int not null
);

revoke all on private.coral_default_bots from public, anon, authenticated;

insert into private.coral_default_bots (name, code, position) values ('Drifter', $bot$# Level 1 - Drifter
#
# Plays any legal move at random.
import random

NAME = "Drifter"
COLOR = "#9ad0ec"


def decide(state):
    return random.choice(legal_moves(state))
$bot$, 1)
on conflict (name) do update set code = excluded.code, position = excluded.position;

insert into private.coral_default_bots (name, code, position) values ('Brute', $bot$# Level 2 - Brute
#
# Always places its biggest piece that fits, anywhere. Big pieces score the most and only get harder
# to fit as the reef fills up, but it pays no attention to where it grows.
import random

NAME = "Brute"
COLOR = "#e8a87c"


def decide(state):
    moves = legal_moves(state)
    biggest = max([m.size for m in moves])
    return random.choice([m for m in moves if m.size == biggest])
$bot$, 2)
on conflict (name) do update set code = excluded.code, position = excluded.position;

insert into private.coral_default_bots (name, code, position) values ('Pearl Diver', $bot$# Basic - Pearl Diver
#
# The Brute's greedy rule, but on points instead of size: plays whichever legal move scores the
# most right now, pearls included, picking at random among the moves that tie.
import random

NAME = "Pearl Diver"
COLOR = "#d96ba0"


def decide(state):
    moves = legal_moves(state)
    best = max([m.points for m in moves])
    return random.choice([m for m in moves if m.points == best])
$bot$, 3)
on conflict (name) do update set code = excluded.code, position = excluded.position;

-- Gives a team a copy of each original it does not have yet.
create or replace function private.coral_add_default_bots(team uuid)
returns void
language plpgsql
security definer
set search_path = ''
as $$
declare
    original record;
    new_bot uuid;
begin
    for original in select * from private.coral_default_bots order by position loop
        insert into public.coral_bots (team_id, name)
        values (team, original.name)
        on conflict (team_id, name) do nothing
        returning id into new_bot;
        if new_bot is not null then
            insert into public.coral_bot_versions (bot_id, code, note, saved_by)
            values (new_bot, original.code, 'original', null);
        end if;
    end loop;
end;
$$;

revoke execute on function private.coral_add_default_bots(uuid) from public, anon, authenticated;

-- Organizer only: create a team, with its copies of the basic bots, and get its join code.
create or replace function public.coral_create_team(team_name text)
returns table (id uuid, name text, join_code text)
language plpgsql
volatile
set search_path = ''
as $$
declare
    team public.coral_teams;
begin
    insert into public.coral_teams (name, join_code)
    values (team_name, private.coral_new_join_code())
    returning * into team;
    perform private.coral_add_default_bots(team.id);
    return query select team.id, team.name, team.join_code;
end;
$$;

revoke execute on function public.coral_create_team(text) from public, anon, authenticated;

-- The originals were saved by nobody in the team: show them as saved by Coral Clash.
create or replace function private.coral_saver_name(team uuid, saver uuid)
returns text
language sql
stable
set search_path = ''
as $$
    select case
        when saver is null then 'Coral Clash'
        else coalesce(
            (select display_name from public.coral_team_members
             where team_id = team and user_id = saver),
            'someone'
        )
    end;
$$;

-- Teams created before this file ran get their copies now.
do $$
begin
    perform private.coral_add_default_bots(id) from public.coral_teams;
end;
$$;
