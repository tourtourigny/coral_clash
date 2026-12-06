-- Checks that each team only reaches its own data and that saves never overwrite unseen work.
-- Run after supabase_shim.sql and the migrations (tests/run.sh does both).
\set ON_ERROR_STOP on

insert into auth.users values
    ('00000000-0000-0000-0000-00000000000a'),
    ('00000000-0000-0000-0000-00000000000b'),
    ('00000000-0000-0000-0000-00000000000c'),
    ('00000000-0000-0000-0000-00000000000d');

create temp table codes as
select name, join_code from public.coral_create_team('Corals') union all
select name, join_code from public.coral_create_team('Urchins');
grant select on codes to authenticated;

create function pg_temp.act_as(uid text) returns void language plpgsql as $$
begin
    perform set_config('request.jwt.claim.sub', uid, false);
    execute 'set role authenticated';
end;
$$;

-- Alice joins Corals with a lower-case, dash-less code and creates a bot; Dave joins Corals too.
select pg_temp.act_as('00000000-0000-0000-0000-00000000000a');
select * from public.coral_join_team(
    (select lower(replace(join_code, '-', '')) from codes where name = 'Corals'), 'Alice');
create temp table alice_bot as
select * from public.coral_create_bot((select id from public.coral_teams), 'reefer', 'v1');
grant select on alice_bot to authenticated;
reset role;
select pg_temp.act_as('00000000-0000-0000-0000-00000000000d');
select * from public.coral_join_team((select join_code from codes where name = 'Corals'), 'Dave');
reset role;

-- Bob joins Urchins and cannot see or touch anything of Corals.
select pg_temp.act_as('00000000-0000-0000-0000-00000000000b');
select * from public.coral_join_team((select join_code from codes where name = 'Urchins'), 'Bob');
do $$
begin
    assert (select count(*) from public.coral_teams) = 1, 'Bob sees only his team';
    assert (select name from public.coral_teams) = 'Urchins', 'Bob sees Urchins';
    assert (select count(*) from public.coral_bots) = 3, 'Bob sees only the Urchins bots';
    assert (select count(*) from public.coral_bots where name = 'reefer') = 0,
        'Bob cannot see Corals bots';
    assert (select count(*) from public.coral_bot_versions) = 3, 'Bob cannot see Corals code';
    assert (select count(*) from public.coral_team_members) = 1, 'Bob sees only Urchins members';
    assert (select count(*) from public.coral_team_bots(
            (select team_id from public.coral_bots where false))) = 0,
        'team_bots of no team is empty';
    assert (select count(*) from public.coral_bot_history((select bot_id from alice_bot))) = 0,
        'history of a foreign bot is empty';
    begin
        perform public.coral_save_bot(
            (select bot_id from alice_bot), (select version_id from alice_bot), 'stolen');
        assert false, 'Bob cannot save Corals bots';
    exception when sqlstate 'PT404' then null;
    end;
    begin
        perform public.coral_create_bot(
            (select id from public.coral_teams where false), 'x', 'y');
        assert false, 'creating a bot needs a team you are in';
    exception when insufficient_privilege then null;
    end;
    begin
        insert into public.coral_teams (name, join_code) values ('Mine', 'AAAA-AAAA');
        assert false, 'participants cannot create teams';
    exception when insufficient_privilege then null;
    end;
    begin
        perform public.coral_create_team('Mine');
        assert false, 'participants cannot call coral_create_team';
    exception when insufficient_privilege then null;
    end;
    begin
        perform public.coral_join_team('NOPE-NOPE');
        assert false, 'a wrong code is rejected';
    exception when sqlstate 'PT404' then null;
    end;
end $$;
reset role;

-- Alice and Dave both edit version 1. Dave saves first; Alice's save is refused, then she
-- overwrites on purpose by saving on top of the latest version.
select pg_temp.act_as('00000000-0000-0000-0000-00000000000d');
select * from public.coral_save_bot(
    (select bot_id from alice_bot), (select version_id from alice_bot), 'v2 by Dave', 'faster');
reset role;
select pg_temp.act_as('00000000-0000-0000-0000-00000000000a');
do $$
declare
    latest bigint;
begin
    begin
        perform public.coral_save_bot(
            (select bot_id from alice_bot), (select version_id from alice_bot), 'v2 by Alice');
        assert false, 'a stale save is refused';
    exception when sqlstate 'PT409' then null;
    end;
    select version_id into latest from public.coral_team_bots(
        (select id from public.coral_teams)) where name = 'reefer';
    perform public.coral_save_bot((select bot_id from alice_bot), latest, 'v3 by Alice');

    assert (select code from public.coral_team_bots((select id from public.coral_teams))
            where name = 'reefer') = 'v3 by Alice', 'team_bots shows the latest code';
    assert (select saved_by_name from public.coral_team_bots((select id from public.coral_teams))
            where name = 'reefer') = 'Alice', 'team_bots names the saver';
    assert (select array_agg(saved_by_name order by version_id)
            from public.coral_bot_history((select bot_id from alice_bot)))
        = array['Alice', 'Dave', 'Alice'], 'history lists every save, oldest last';
    assert (select note from public.coral_bot_history((select bot_id from alice_bot))
            where saved_by_name = 'Dave') = 'faster', 'history keeps notes';
    assert (select array_agg(version_number order by version_id)
            from public.coral_bot_history((select bot_id from alice_bot)))
        = array[1, 2, 3], 'each bot numbers its own versions from 1';
    assert (select version_number from public.coral_team_bots((select id from public.coral_teams))
            where name = 'reefer') = 3, 'team_bots gives the latest number';
    begin
        insert into public.coral_bot_versions (bot_id, code)
        values ((select bot_id from alice_bot), 'sneaky');
        assert false, 'versions are only written by the save functions';
    exception when insufficient_privilege then null;
    end;
    begin
        update public.coral_bot_versions set code = 'x';
        assert false, 'versions are immutable';
    exception when insufficient_privilege then null;
    end;
end $$;
reset role;

-- Every team has its own copies of the three basic bots, saved by Coral Clash as "original".
-- Alice changes the Corals Drifter; the Urchins Drifter and the original are untouched.
select pg_temp.act_as('00000000-0000-0000-0000-00000000000a');
do $$
declare
    drifter record;
begin
    assert (select array_agg(name order by name)
            from public.coral_team_bots((select id from public.coral_teams))
            where name <> 'reefer') = array['Brute', 'Drifter', 'Pearl Diver'],
        'Corals start with the three basic bots';
    select * into drifter from public.coral_team_bots((select id from public.coral_teams))
    where name = 'Drifter';
    assert drifter.saved_by_name = 'Coral Clash', 'the originals are saved by Coral Clash';
    assert drifter.code like '%NAME = "Drifter"%', 'the copy has the Drifter code';
    assert (select note from public.coral_bot_history(drifter.bot_id)) = 'original',
        'the copy is noted as the original';
    perform public.coral_save_bot(drifter.bot_id, drifter.version_id, 'Corals drifter');
    begin
        perform count(*) from private.coral_default_bots;
        assert false, 'players cannot read the originals table';
    exception when insufficient_privilege then null;
    end;
end $$;
reset role;
select pg_temp.act_as('00000000-0000-0000-0000-00000000000b');
do $$
begin
    assert (select code from public.coral_team_bots((select id from public.coral_teams))
            where name = 'Drifter') like '%NAME = "Drifter"%',
        'the Urchins Drifter is still the original';
end $$;
reset role;
do $$
begin
    assert (select code from private.coral_default_bots where name = 'Drifter')
        like '%NAME = "Drifter"%', 'the original is unchanged';
    assert (select count(distinct b.id) from public.coral_bots b where b.name = 'Drifter') =
        (select count(*) from public.coral_teams), 'each team has its own Drifter';
end $$;

-- Carol has joined nothing and sees nothing; signed-out visitors have no access at all.
select pg_temp.act_as('00000000-0000-0000-0000-00000000000c');
do $$
begin
    assert (select count(*) from public.coral_teams) = 0, 'Carol sees no team';
    assert (select count(*) from public.coral_bots) = 0, 'Carol sees no bot';
end $$;
reset role;
set role anon;
do $$
begin
    perform count(*) from public.coral_bots;
    assert false, 'anon cannot read bots';
exception when insufficient_privilege then null;
end $$;
do $$
begin
    perform public.coral_join_team('AAAA-AAAA');
    assert false, 'anon cannot join';
exception when insufficient_privilege then null;
end $$;
reset role;

-- Dave leaves Corals and loses access.
select pg_temp.act_as('00000000-0000-0000-0000-00000000000d');
delete from public.coral_team_members where user_id = auth.uid();
do $$
begin
    assert (select count(*) from public.coral_bots) = 0, 'Dave left and sees no bot';
end $$;
reset role;

select 'all access rule checks passed' as result;
