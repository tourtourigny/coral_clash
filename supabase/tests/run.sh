#!/usr/bin/env bash
# Applies the migrations to a throwaway Postgres in Docker and runs the access rule checks, then
# puts PostgREST (the REST layer of Supabase) in front of it and runs the Rust client against it.
set -euo pipefail
cd "$(dirname "$0")"
network=coral-supabase-test
db=coral-supabase-db
rest=coral-supabase-rest
port=54339
rest_port=54340
secret=coral-clash-test-secret-at-least-32-chars

cleanup() { docker rm -f "$db" "$rest" >/dev/null 2>&1 || true; docker network rm "$network" >/dev/null 2>&1 || true; }
cleanup
trap cleanup EXIT
docker network create "$network" >/dev/null
docker run -d --name "$db" --network "$network" -e POSTGRES_PASSWORD=test -p "$port:5432" \
    postgres:16-alpine >/dev/null
until docker exec "$db" pg_isready -U postgres -h 127.0.0.1 >/dev/null 2>&1; do sleep 1; done
export PGPASSWORD=test
psql=(psql -h 127.0.0.1 -p "$port" -U postgres -q -v ON_ERROR_STOP=1)
"${psql[@]}" -f supabase_shim.sql
# A team created before the default bots existed, to check it gets them when that migration runs.
migrations=(../migrations/*.sql)
"${psql[@]}" -f "${migrations[0]}"
"${psql[@]}" -c "select public.coral_create_team('Early')" >/dev/null
for migration in "${migrations[@]:1}"; do
    "${psql[@]}" -f "$migration"
done
early=$("${psql[@]}" -At -c "select string_agg(b.name, ',' order by b.name) from public.coral_bots b
    join public.coral_teams t on t.id = b.team_id where t.name = 'Early'")
[[ "$early" == "Brute,Drifter,Pearl Diver" ]] || { echo "Early team bots: $early" >&2; exit 1; }
"${psql[@]}" -f access_rules.sql | tail -3

# The originals in the database are exactly the files in bots/, and the migration is up to date.
for entry in "Drifter:level1_drifter" "Brute:level2_brute" "Pearl Diver:basic_pearl_diver"; do
    "${psql[@]}" -At -c "select code from private.coral_default_bots where name = '${entry%%:*}'" \
        | diff - <(cat "../../bots/${entry#*:}.py"; echo) >/dev/null \
        || { echo "the ${entry%%:*} original differs from bots/${entry#*:}.py" >&2; exit 1; }
done
regenerated=$(mktemp)
../generate_default_bots.sh "$regenerated" >/dev/null
diff -q "$regenerated" ../migrations/20261110010000_coral_default_bots.sql >/dev/null \
    || { echo "run supabase/generate_default_bots.sh: the default bots migration is out of date" >&2; exit 1; }
echo "default bots match bots/"

# Two fresh players and a team for the client test.
erin=00000000-0000-0000-0000-0000000000e1
finn=00000000-0000-0000-0000-0000000000f1
"${psql[@]}" -c "insert into auth.users values ('$erin'), ('$finn')"
code=$("${psql[@]}" -At -c "select join_code from public.coral_create_team('Anemones')")

docker run -d --name "$rest" --network "$network" -p "$rest_port:3000" \
    -e PGRST_DB_URI="postgres://authenticator:authenticator@$db:5432/postgres" \
    -e PGRST_DB_SCHEMAS=public -e PGRST_DB_ANON_ROLE=anon -e PGRST_JWT_SECRET="$secret" \
    postgrest/postgrest:v12.2.3 >/dev/null
until curl -sf "http://127.0.0.1:$rest_port/" >/dev/null; do sleep 1; done

b64url() { openssl base64 -A | tr '+/' '-_' | tr -d '='; }
token() {
    local header payload signature
    header=$(printf '{"alg":"HS256","typ":"JWT"}' | b64url)
    payload=$(printf '{"sub":"%s","role":"authenticated","exp":4102444800}' "$1" | b64url)
    signature=$(printf '%s.%s' "$header" "$payload" | openssl dgst -sha256 -hmac "$secret" -binary | b64url)
    printf '%s.%s.%s' "$header" "$payload" "$signature"
}

cd ../..
CORAL_TEST_REST_URL="http://127.0.0.1:$rest_port" CORAL_TEST_CODE="$code" \
    CORAL_TEST_TOKEN_A="$(token "$erin")" CORAL_TEST_USER_A="$erin" \
    CORAL_TEST_TOKEN_B="$(token "$finn")" CORAL_TEST_USER_B="$finn" \
    cargo test -q -p coral-online --test postgrest
