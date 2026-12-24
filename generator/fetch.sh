#!/usr/bin/env bash
# Downloads the live data the generator draws from. Needs an authenticated `gh`.
set -euo pipefail
dir="${1:?usage: fetch.sh <data-dir>}"
mkdir -p "$dir"

gh api graphql -f query='{ user(login: "Ferrb9579") { contributionsCollection { contributionCalendar {
  totalContributions weeks { contributionDays { contributionCount } } } } } }' > "$dir/calendar.json"
