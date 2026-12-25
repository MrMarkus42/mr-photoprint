#!/usr/bin/env bash
# Every crate version that is new since the last release must have been public for at least
# 14 days: hijacked or broken releases are usually found within that time.
# An urgent security fix can be let through: CRATE_AGE_EXCEPT="name@1.2.3 other@4.5.6"
set -euo pipefail
min_days=14
base=$(git describe --tags --abbrev=0 HEAD^)
list() { awk '/^name = /{n=$3} /^version = /{v=$3} /^source = "registry/{gsub(/"/,"",n); gsub(/"/,"",v); print n"@"v}' | sort -u; }
new=$(comm -13 <(git show "$base:Cargo.lock" | list) <(list < Cargo.lock))
now=$(date +%s)
bad=0
for c in $new; do
    created=$(curl -sSf --retry 3 -A dependency-age-check "https://crates.io/api/v1/crates/${c%@*}/${c##*@}" | jq -r .version.created_at)
    days=$(( (now - $(date -d "$created" +%s)) / 86400 ))
    if (( days < min_days )) && [[ " ${CRATE_AGE_EXCEPT:-} " != *" $c "* ]]; then
        echo "TOO NEW  $c  ($days days)"
        bad=1
    else
        echo "ok       $c  ($days days)"
    fi
    sleep 1
done
exit $bad
