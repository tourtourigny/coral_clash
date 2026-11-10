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
for migration in ../migrations/*.sql; do
    "${psql[@]}" -f "$migration"
done
"${psql[@]}" -f access_rules.sql | tail -3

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
