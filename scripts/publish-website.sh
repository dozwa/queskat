#!/usr/bin/env bash
# Builds the landing page for the newest published release and puts it on the branch `website`,
# from which the server fetches it. The workflow website.yml runs it; by hand it works the same,
# from a clone that may push (needs `gh`).
#
#   scripts/publish-website.sh          # build, check, push
#   scripts/publish-website.sh --dry    # build and check only
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

if [ -n "$(git status --porcelain -- site)" ]; then
  echo "site/ holds changes that are not committed." >&2
  exit 1
fi
# the alphas are pre-releases, so GitHub's "latest release" does not know them
tag=$(gh release list --exclude-drafts --limit 1 --json tagName --jq '.[0].tagName')
gh release download "$tag" --dir "$work" --pattern latest.json
version=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["version"])' "$work/latest.json")
day=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["pub_date"][:10])' "$work/latest.json")
if [ "v$version" != "$tag" ]; then
  echo "latest.json of $tag names the version $version." >&2
  exit 1
fi
python3 site/build.py --version "$version" --date "$day" --final

# every download the page offers is a file of the release
gh release view "$tag" --json assets --jq '.assets[].name' > "$work/there"
grep -rhoE '/releases/download/[^"]+' site/dist --include='*.html' | sort -u > "$work/links"
while read -r link; do
  if [ "${link%/*}" != "/releases/download/$tag" ] || ! grep -qxF "${link##*/}" "$work/there"; then
    echo "The page offers a file $tag does not have: $link" >&2
    exit 1
  fi
done < "$work/links"
[ "${1:-}" != --dry ] || exit 0

export GIT_INDEX_FILE="$work/index"
git --git-dir="$(git rev-parse --absolute-git-dir)" --work-tree="$PWD/site/dist" -C site/dist add --all --force .
tree=$(git write-tree)
unset GIT_INDEX_FILE
parent=()
if git fetch -q origin website 2> /dev/null; then
  if [ "$(git rev-parse 'FETCH_HEAD^{tree}')" = "$tree" ]; then
    echo "The branch website is at this state already."
    exit 0
  fi
  parent=(-p "$(git rev-parse FETCH_HEAD)")
fi
commit=$(git commit-tree "$tree" ${parent[@]+"${parent[@]}"} -m "The landing page for $tag, from $(git rev-parse --short HEAD)")
git push origin "$commit:refs/heads/website"
