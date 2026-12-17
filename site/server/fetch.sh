#!/bin/sh
# Fetches the landing page's files from the branch `website` when there is something new.
# Runs every ten minutes (/etc/cron.d/queskat-site) as the user `queskat-site`, who may write only
# /srv/queskat-site/html and /srv/queskat-site/repo. Messages: journalctl -t queskat-site
set -eu
cd /srv/queskat-site
exec 9> repo/lock
flock -n 9 || exit 0

export HOME=/srv/queskat-site GIT_TERMINAL_PROMPT=0 GIT_CONFIG_NOSYSTEM=1
url=https://github.com/dozwa/queskat.git
[ -d repo/git ] || git init -q --bare repo/git
git() { command git --git-dir=repo/git "$@"; }
# 2: there is no such branch (yet), so there is nothing to show
found=0
timeout 60 git ls-remote --exit-code "$url" refs/heads/website > /dev/null || found=$?
[ "$found" != 2 ] || exit 0
timeout 120 git --git-dir=repo/git -c fetch.fsckObjects=true fetch -q --depth 1 "$url" refs/heads/website
new=$(git rev-parse FETCH_HEAD)
[ "$new" != "$(cat repo/state 2> /dev/null || true)" ] || exit 0

# plain files only (no links, nothing executable), 20 MB at most together, every page there, no marks of a draft
if git ls-tree -r "$new" | grep -qv '^100644 blob '; then
  echo "ERROR: ${new} holds something other than plain files, nothing taken"; exit 1
fi
size=$(git ls-tree -rl "$new" | awk '{ n += $4 } END { print n + 0 }')
[ "$size" -le 20000000 ] || { echo "ERROR: ${new} is too large with ${size} bytes, nothing taken"; exit 1; }
for page in index.html en/index.html impressum.html datenschutz.html en/imprint.html en/privacy.html style.css; do
  git cat-file -e "$new:$page" 2> /dev/null || { echo "ERROR: ${new} has no ${page}, nothing taken"; exit 1; }
done
if git grep -qF '[[' "$new" -- '*.html'; then
  echo "ERROR: a page of ${new} still holds a [[…]] part, nothing taken"; exit 1
fi

rm -rf repo/new; mkdir repo/new
git archive --output=repo/new.tar "$new"
tar -xf repo/new.tar -C repo/new
rsync -rtc --delete --delay-updates --chmod=D755,F644 repo/new/ html/
rm -rf repo/new repo/new.tar
echo "$new" > repo/state
echo "The landing page is now at ${new}"
