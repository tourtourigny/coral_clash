# Organizer guide

How to set up teams for a Coral Clash challenge. Participants only need the join code of their
team and the link to the game: https://arcade.ryzome.ai/@user-pjml/coral_clash

## Setup (once)

The game uses the same free Supabase project as the Aqua game; its tables all start with `coral_`.

1. If the project was paused (free projects pause after a week without use), restore it from the
   Supabase dashboard.
2. **Authentication > Sign In / Providers:** turn on **Allow anonymous sign-ins**. Under
   **Authentication > Rate Limits**, raise the anonymous sign-ins limit (30 per hour per IP by
   default) if a whole class will join from one network.
3. **SQL Editor:** run the files in `supabase/migrations/` in order, each once:
   `20261110000000_coral_teams_and_bots.sql`, `20261110010000_coral_default_bots.sql`, then
   `20261205000000_coral_version_numbers.sql` (numbers each bot's versions v1, v2, v3...). A
   project set up before December 2026 only needs the last one.
4. Create each team and hand out its code:

   ```sql
   select * from public.coral_create_team('Les Coraux');   -- returns the join code, e.g. K7MP-2QXA
   select public.coral_new_join_code('<team id>');         -- replaces a leaked code
   ```

Every team starts with its own copy of the three bots it has to beat (Drifter, Brute and Pearl Diver) as
team bots at version 1, shown as saved by "Coral Clash". Teams change their copies freely; the
originals and other teams' copies stay as they are. Teams created before the second file ran get
their copies when it runs. After changing one of those bots in `bots/`, run
`supabase/generate_default_bots.sh` and apply the regenerated file again: teams created from then
on get the new code, and existing copies are left alone.

The December 2026 update added explanations to those three bots. To give teams created from now
on the explained versions, run `20261110010000_coral_default_bots.sql` again in the SQL Editor.

Players can only see and change their own team's bots; nobody can create teams or change saved
versions from the game. `supabase/tests/run.sh` checks these rules on a throwaway database in
Docker, then runs the Rust client against PostgREST (the REST layer of Supabase) to check joining,
saving, conflicts, history and leaving end to end.

## Trying teamwork on one computer

Run a second copy of the game as another player:
`CORAL_SESSION_FILE=/tmp/second.json cargo run --release -- --editor`.

The game signs in anonymously and remembers the device (natively in
`~/.config/coral-clash/session.json`, in the browser in `localStorage`), so participants stay in
their team next time.
