#!/usr/bin/env bash
# Downloads the live data the generator draws from. Needs an authenticated `gh`.
set -euo pipefail
dir="${1:?usage: fetch.sh <data-dir>}"
mkdir -p "$dir"

gh api graphql -f query='{ user(login: "Ferrb9579") { contributionsCollection { contributionCalendar {
  totalContributions weeks { contributionDays { contributionCount } } } } } }' > "$dir/calendar.json"
gh api 'users/Ferrb9579/repos?sort=pushed&per_page=100' > "$dir/user-repos.json"
gh api 'orgs/FabortLabs/repos?type=public&sort=pushed&per_page=100' > "$dir/org-repos.json"
