#!/usr/bin/env bash
# Puts feeds/profile-feed.yml into a repo, and finds the repos that lack it.
# Runs on your machine under your own `gh` login: no token is stored anywhere
# for this, and nothing here reads or sets a secret's value.
#
#   feeds/rollout.sh --audit
#       Every repo you pushed to this year (forks, archives and this repo
#       left out): whether it has the workflow, whether its copy matches the
#       template, its feed key, and whether it holds PROFILE_FEED_TOKEN.
#
#   feeds/rollout.sh <owner/repo> <key> <TICKER> <series> <round>
#       Writes the workflow to a `profile-feed` branch in that repo and opens
#       a pull request, assigned to you. Merging is left to you.
#         key     feed file here: data/feeds/<key>.json (a-z, 0-9, hyphen)
#         TICKER  label in feed commit messages (A-Z, 0-9; up to 6)
#         series  true:  the repo's dates and weekly line totals are published,
#                        on every push and once a day.
#                 false: nothing that dates or charts the work. Rounded
#                        totals, once a month, never on a push.
#         round   true: counts are rounded down. Must be true when series is
#                 false.
#
# This repo is public, and every version of a feed file stays in its history:
# how often a repo publishes shows when it was worked on. That is why a repo
# with series=false publishes monthly, in rounded steps.
#
# Repo names are arguments, never written to a file here; for a private repo
# pick a key and ticker that do not name it, since both appear in this repo's
# file names and commit messages.
#
# PROFILE_FEED_TOKEN can write to this repo. Add it only to repos where
# everyone with write access is someone you would let do that.
#
# Optional: COMMIT_TRAILER is appended to the commit message and PR_FOOTER to
# the pull request description.
set -euo pipefail

PROFILE_REPO="justinjohnson-dev/justinjohnson-dev"
WORKFLOW=".github/workflows/profile-feed.yml"
SECRET="PROFILE_FEED_TOKEN"
BRANCH="profile-feed"
TEMPLATE="$(cd "$(dirname "$0")" && pwd)/profile-feed.yml"

die() {
  echo "rollout: $*" >&2
  exit 1
}

command -v gh >/dev/null || die "gh is not installed"
command -v jq >/dev/null || die "jq is not installed"
[ -f "$TEMPLATE" ] || die "template not found: $TEMPLATE"

# The template as a repo carries it: without the "Template, not run here"
# header, with that repo's env block and default branch.
render() { # key ticker series round default_branch
  awk -v key="$1" -v ticker="$2" -v series="$3" -v round="$4" -v branch="$5" '
    !body && /^# Template, not run here/ { skip = 1 }
    skip { if ($0 == "#") { skip = 0; body = 1 } next }
    { body = 1 }
    # A repo that withholds its series: no push trigger, and monthly.
    series != "true" && /^  push:$/ { drop = 1; next }
    drop { drop = 0; if ($0 ~ /^    branches: /) next }
    series != "true" && /^    - cron: / {
      print "    - cron: \"47 20 1 * *\" # monthly, and never on a push: see the note above"
      next
    }
    /^  KEY: /    { sub(/^  KEY: [^ ]+/, "  KEY: " key) }
    /^  TICKER: / { sub(/^  TICKER: [^ ]+/, "  TICKER: " ticker) }
    /^  SERIES: / { sub(/^  SERIES: "[a-z]+"/, "  SERIES: \"" series "\"") }
    /^  ROUND: /  { sub(/^  ROUND: "[a-z]+"/, "  ROUND: \"" round "\"") }
    /^    branches: \[main\]/ { sub(/\[main\]/, "[" branch "]") }
    { print }
  ' "$TEMPLATE"
}

# One env value from a workflow's text on stdin, quotes and comment removed.
env_value() { # name
  sed -n -E "s/^  $1: \"?([A-Za-z0-9-]+)\"?.*/\1/p" | head -n 1
}

# The workflow on a branch of a repo, or nothing if it is not there.
fetch_workflow() { # repo ref
  gh api "repos/$1/contents/$WORKFLOW?ref=$2" --jq .content 2>/dev/null | base64 --decode 2>/dev/null || true
}

has_secret() { # repo
  {
    gh api "repos/$1/actions/secrets" --jq '.secrets[].name' 2>/dev/null || true
    gh api "repos/$1/actions/organization-secrets" --jq '.secrets[].name' 2>/dev/null || true
  } | grep -qx "$SECRET"
}

audit() {
  local year repos repo branch current key status secret keys dupes
  year=$(date -u +%Y)
  repos=$(gh api "user/repos?per_page=100&affiliation=owner,collaborator,organization_member" --paginate \
    --jq ".[] | select(.pushed_at >= \"$year-01-01\" and (.fork | not) and (.archived | not)) | [.full_name, .default_branch] | @tsv")
  keys=""
  printf '%-44s %-9s %-8s %s\n' "REPO" "WORKFLOW" "KEY" "SECRET"
  while IFS=$'\t' read -r repo branch; do
    [ -n "$repo" ] || continue
    [ "$repo" = "$PROFILE_REPO" ] && continue
    current=$(fetch_workflow "$repo" "$branch")
    key="-"
    if [ -z "$current" ]; then
      status="missing"
    else
      key=$(printf '%s\n' "$current" | env_value KEY)
      keys="$keys$key"$'\n'
      if [ "$current" = "$(render "$key" \
        "$(printf '%s\n' "$current" | env_value TICKER)" \
        "$(printf '%s\n' "$current" | env_value SERIES)" \
        "$(printf '%s\n' "$current" | env_value ROUND)" "$branch")" ]; then
        status="ok"
      else
        status="outdated"
      fi
    fi
    if has_secret "$repo"; then secret="set"; else secret="MISSING"; fi
    printf '%-44s %-9s %-8s %s\n' "$repo" "$status" "$key" "$secret"
  done <<<"$repos"
  dupes=$(printf '%s' "$keys" | sort | uniq -d)
  if [ -n "$dupes" ]; then
    echo
    echo "Two repos share a key and overwrite each other's feed: $(echo "$dupes" | tr '\n' ' ')"
  fi
}

rollout() { # repo key ticker series round
  local repo="$1" key="$2" ticker="$3" series="$4" round="$5"
  local default base want have sha title message body url
  [[ "$repo" =~ ^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$ && "$repo" != *..* ]] || die "repo must be owner/name"
  [[ "$key" =~ ^[a-z0-9][a-z0-9-]{0,30}$ ]] || die "key must be lowercase letters, digits and hyphens"
  [[ "$ticker" =~ ^[A-Z0-9]{1,6}$ ]] || die "TICKER must be 1 to 6 capitals or digits"
  [[ "$series" =~ ^(true|false)$ ]] || die "series must be true or false"
  [[ "$round" =~ ^(true|false)$ ]] || die "round must be true or false"
  [ "$series" = "true" ] || [ "$round" = "true" ] || die "a repo that withholds its series always rounds: use round=true"
  [ "$repo" != "$PROFILE_REPO" ] || die "the profile repo does not feed itself"

  default=$(gh api "repos/$repo" --jq .default_branch)
  want=$(render "$key" "$ticker" "$series" "$round" "$default")
  have=$(fetch_workflow "$repo" "$default")
  if [ "$want" = "$have" ]; then
    echo "$repo: already up to date"
    return 0
  fi

  base=$(gh api "repos/$repo/git/ref/heads/$default" --jq .object.sha)
  url=$(gh pr list --repo "$repo" --head "$BRANCH" --state open --json url --jq '.[0].url // empty')
  if ! gh api "repos/$repo/git/ref/heads/$BRANCH" >/dev/null 2>&1; then
    gh api -X POST "repos/$repo/git/refs" -f ref="refs/heads/$BRANCH" -f sha="$base" >/dev/null
  elif [ -z "$url" ]; then
    # Left over from a pull request that was merged or closed: start again
    # from the default branch. With one still open the branch is updated in
    # place, because emptying it would close that pull request.
    gh api -X PATCH "repos/$repo/git/refs/heads/$BRANCH" -f sha="$base" -F force=true >/dev/null
  fi

  if [ "$series" = "true" ]; then
    title="Publish this repo's stats to the profile feed on every merge"
  else
    title="Publish this repo's rounded totals to the profile feed once a month"
  fi
  message="$title"
  if [ -n "${COMMIT_TRAILER:-}" ]; then message="$message"$'\n\n'"$COMMIT_TRAILER"; fi
  # Empty when the file is not there yet. `gh` prints the error body on a
  # 404, so a failed lookup must not leave that text in the variable.
  sha=$(gh api "repos/$repo/contents/$WORKFLOW?ref=$BRANCH" --jq .sha 2>/dev/null) || sha=""
  if [ "$(fetch_workflow "$repo" "$BRANCH")" = "$want" ]; then
    : # An open pull request already carries this version.
  elif [ -n "$sha" ]; then
    gh api -X PUT "repos/$repo/contents/$WORKFLOW" -f message="$message" -f branch="$BRANCH" \
      -f content="$(printf '%s\n' "$want" | base64 | tr -d '\n')" -f sha="$sha" >/dev/null
  else
    gh api -X PUT "repos/$repo/contents/$WORKFLOW" -f message="$message" -f branch="$BRANCH" \
      -f content="$(printf '%s\n' "$want" | base64 | tr -d '\n')" >/dev/null
  fi

  body="Adds or updates \`$WORKFLOW\`, written from the template in $PROFILE_REPO.

It publishes aggregate numbers about this repo to the public profile: commit and merged-PR counts, bytes per language, and line totals."
  if [ "$series" = "true" ]; then
    body="$body It runs on every push to \`$default\` and once a day, and the line totals are weekly, with the repo's first and latest commit dates."
    if [ "$round" = "true" ]; then body="$body Commit and PR counts are rounded down."; fi
  else
    body="$body It runs once a month and never on a push, because each version it publishes stays in the profile repo's public history and its timing would show when this repo was worked on. Every number is rounded down (commits to 50, PRs to 10, bytes per language to 10,000, lines per year to 1,000). No dates and no weekly history leave this repo."
  fi
  body="$body No code, file names, commit messages or branch names are published.

Needs the \`$SECRET\` secret in this repo: a token that can write Contents on $PROFILE_REPO and nothing else."
  if [ -n "${PR_FOOTER:-}" ]; then body="$body"$'\n\n'"$PR_FOOTER"; fi

  if [ -z "$url" ]; then
    url=$(gh pr create --repo "$repo" --base "$default" --head "$BRANCH" \
      --title "$title" --body "$body")
  fi
  # Assigned to whoever runs this. Through the API, because `gh pr edit`
  # wants a project scope that a default login does not have.
  gh api -X POST "repos/$repo/issues/${url##*/}/assignees" \
    -f "assignees[]=$(gh api user --jq .login)" >/dev/null 2>&1 \
    || echo "$repo: could not assign the pull request to you" >&2
  echo "$repo: $url"
  has_secret "$repo" || echo "$repo: $SECRET is not set; the workflow fails until you add it: gh secret set $SECRET --repo $repo"
}

case "${1:-}" in
  --audit)
    [ $# -eq 1 ] || die "--audit takes no other arguments"
    audit
    ;;
  -h | --help | "")
    sed -n '2,/^set -euo/p' "$0" | sed -e '$d' -e 's/^# \{0,1\}//'
    ;;
  *)
    [ $# -eq 5 ] || die "usage: rollout.sh <owner/repo> <key> <TICKER> <series> <round>  (or --audit)"
    rollout "$@"
    ;;
esac
