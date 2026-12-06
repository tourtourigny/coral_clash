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

insert into private.coral_default_bots (name, code, position) values ('Drifter', $bot$# Drifter
#
# The idea: play any move, at random.
#
# Good at: nothing! It is the simplest bot that works, so it is a good start.
# Weak at: it does not care about size, pearls or room to grow.
#
# Try this:
# - Add print(len(legal_moves(state))) in decide, play a match and read the Console.
# - Change NAME and COLOR to make the bot yours.
import random

NAME = "Drifter"
COLOR = "#9ad0ec"


def decide(state):
    # Every move you can play now. The list is never empty: when you can't
    # play, the game skips your turn without asking.
    moves = legal_moves(state)

    # Pick one of them at random.
    return random.choice(moves)
$bot$, 1)
on conflict (name) do update set code = excluded.code, position = excluded.position;

insert into private.coral_default_bots (name, code, position) values ('Brute', $bot$# Brute
#
# The idea: always place the biggest piece that fits.
#
# Good at: big pieces get harder to fit as the reef fills up, so placing them
# first is a good habit.
# Weak at: it ignores pearls, and it does not care where it grows, so it can
# block itself in.
#
# Try this:
# - Use m.points instead of m.size: the bot then also counts pearls.
#   (That is the Pearl Diver.)
# - Among the biggest moves, pick the one closest to the middle of the reef.
import random

NAME = "Brute"
COLOR = "#e8a87c"


def decide(state):
    moves = legal_moves(state)

    # The size of the biggest piece that fits somewhere.
    biggest = max([m.size for m in moves])

    # Keep only the moves with a piece that big...
    big_moves = [m for m in moves if m.size == biggest]

    # ...and pick one of them at random.
    return random.choice(big_moves)
$bot$, 2)
on conflict (name) do update set code = excluded.code, position = excluded.position;

insert into private.coral_default_bots (name, code, position) values ('Pearl Diver', $bot$# Pearl Diver
#
# The idea: play the move that scores the most points right now, pearls
# included. A pearl is worth 3 extra points.
#
# Good at: it never misses a pearl it can reach this turn.
# Weak at: it only thinks about this turn. It does not care about room to grow
# or about taking room away from the others.
#
# Try this:
# - Print best to see how many points the chosen move scores.
# - Look at PEARLS: the pearls are near the middle. Could you head for them
#   earlier, before the others take them?
import random

NAME = "Pearl Diver"
COLOR = "#d96ba0"


def decide(state):
    moves = legal_moves(state)

    # The most points a move can score now: its size, plus 3 per pearl.
    best = max([m.points for m in moves])

    # Keep only the moves that score that much...
    best_moves = [m for m in moves if m.points == best]

    # ...and pick one of them at random.
    return random.choice(best_moves)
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
