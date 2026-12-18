# Developing: the branch `dev` and the branch `main`

| | `dev` | `main` |
|---|---|---|
| Holds | the work in progress | the alpha that is out |
| For | the developer alone | testers outside |
| App | QuesKat Dev | QuesKat |
| Version | `0.1.1-dev` | `0.1.1-alpha` |
| Built | when asked for | when `dev` is merged into it |

Both apps install side by side and keep their own settings and keys. Signing and the details of
the release workflow are in `RELEASING.md`.

**Nothing is committed to `main` directly.** It moves only when a tried state of `dev` is merged
into it, and **every merge into `main` makes an alpha**: the version, the tag, the installers and
the next dev version follow by themselves.

## Day to day: on `dev`

```
git switch dev
cargo test && (cd ui && npm test)       # before a commit
git push                                # CI checks and tests, nothing more
```

Every change gets a line in `CHANGELOG.md` under "On `dev`, in no release".

A change to the window is checked against `docs/INTERFACE.md` before it is committed: which form
a thing takes (inline, dialog, message, explanation, tooltip) is decided there, not anew each time.
What departs from it is fixed, or the rule is changed in the same commit with the reason.

**The user guide in the wiki describes the released state only**, never what is on `dev` alone.
A change on `dev` that an author would notice gets no wiki text yet: its issue gets a note naming
the wiki pages that are due, and they are written when the alpha that carries the change is made
(see below). The window leads to wiki pages from "More" ("In the guide"), by a list of pages
fixed in the app (`GUIDE_PAGES` in `crates/app/src/feedback.rs` and `ui/src/api.ts`): a page the
wiki is to get is added to that list with the change, and a page is never renamed or removed
while a released version still leads to it.

A push is checked and tested by CI (types, formatting, clippy, the tests); **no app is built**.
To have the dev app:

```
ui/node_modules/.bin/tauri dev          # run it from the source, on this computer
ui/node_modules/.bin/tauri build        # an installer of the dev app for this system

gh workflow run ci.yml --ref dev        # or: installers for macOS, Windows and Linux, built by CI
gh run watch                            # wait for it
gh run download <run id>                # fetch them; they are named queskat-dev-<commit>-<system>
```

`--ref dev` is needed: without it CI takes `main`, and refuses to build the dev app from an
alpha's version. The installers stay on the run for 90 days and are seen only by those with
access to the repository.

Fetching and installing such a build, for whoever is to try it, is in `README-DEV.md`.

## From `dev` to `main`: making an alpha

Only from a state that was built as the dev app and tried.

1. Open a pull request from `dev` into `main` (`gh pr create --base main --head dev`). CI checks
   and tests it.
2. Merge it with **"Create a merge commit"** (`gh pr merge --merge`). Not squashed and not
   rebased: the release workflow refuses those, because the two branches would no longer know
   what they share.

The merge starts `.github/workflows/release.yml`, which does the rest:

- **On `main`:** `0.1.1-dev` becomes `0.1.1-alpha` in every file, the entries under "On `dev`, in
  no release" in `CHANGELOG.md` move under a heading "0.1.1, alpha" with the date, and that is
  committed as "Alpha 0.1.1" and tagged `v0.1.1-alpha`.
- **The installers** of QuesKat are built for macOS, Windows and Linux and put into a
  **draft** pre-release, with those changelog entries as its notes.
- **On `dev`:** `main` is merged back and the version becomes `0.1.2-dev`.

**Before the draft is published, the wiki is brought up to this alpha**: go through the
changelog entries of this alpha and the notes on their issues, write the pages that are due
(`git clone https://github.com/dozwa/queskat.wiki.git`), and push. The wiki and the release then
say the same thing on the day testers get it.

Testers see nothing until the draft is published on GitHub: look at the installers first, then
publish. Afterwards `git pull` on `dev` before going on: the workflow has added commits to it.

To release an older state than the tip of `dev`, make the pull request from a branch at that
commit (`git switch -c alpha <commit> && git push -u origin alpha`).

The number is the one `dev` holds. For a larger step, set it on `dev` before the pull request:
`python3 scripts/set-version.py 0.2.0-dev` makes the next alpha `0.2.0-alpha`.

`python3 scripts/release.py alpha` on `main` and `python3 scripts/release.py dev` on `dev` are
what the workflow runs. Neither pushes, so in a clone they show what a merge would do.

## What keeps the two apart

- **The standard is dev.** `src-tauri/tauri.conf.json` is the dev app, so no command makes an
  alpha by accident. Only the release workflow lays `src-tauri/tauri.release.conf.json` over it.
- **Only `main` releases.** The release workflow runs on a push to `main` and on nothing else; a
  tag pushed by hand builds nothing. A version that is tagged already is not released twice.
- **Only a real merge releases.** A squashed or rebased merge of `dev` is refused, and nothing is
  tagged or built.
- **The dev app has a dev version.** CI started by hand stops when the version does not end in
  `-dev`.
- **One version everywhere.** `python3 scripts/set-version.py --check` says which version the
  files hold and whether they agree; CI runs it on every push.
- **Never merge into `main` to try something.** To try a state, build the dev app.

## Repairing an alpha that is out

When testers need a fix and `dev` is not ready to be released, the fix goes into `main` through a
short branch, under the next number, which is set by hand here:

```
git switch -c fix origin/main
# fix, test, commit (or: git cherry-pick <commit from dev>)
python3 scripts/set-version.py 0.1.2-alpha
# CHANGELOG.md: a heading "### 0.1.2, alpha (date)" under "Releases", with the fix
git commit -am "Alpha 0.1.2: <what was repaired>"
git push -u origin fix
gh pr create --base main --head fix && gh pr merge --merge
```

The workflow tags `v0.1.2-alpha`, builds it, merges `main` into `dev` and sets `dev` to
`0.1.3-dev`, so that no two builds share a number. If both branches wrote into the same lines of
`CHANGELOG.md`, that last step stops and says so; the alpha is built all the same, and `main` is
then merged into `dev` by hand.

## Where the branches stand now

`main` is the alpha 0.3.4 (2026-12-17), the twelfth release; `dev` is `0.3.5-dev` and holds beyond it
the first steps in place of the tour and the providers named in the set-up. Both branches have the same workflows: a push is checked and tested, an app is
built only by `gh workflow run ci.yml --ref dev` (the dev app) or by a merge into `main` (an alpha).

## The landing page

`site/` is the page people are sent to: plain HTML and CSS, German at the root and English under
`en/`, with the same type and the same two inks as the app. It loads nothing from other servers,
sets no cookie and counts no visit, and its own privacy page says so.

```
python3 site/build.py            # into site/dist, for the version in latest.json on the branch updates
python3 site/build.py --final    # fails while a placeholder [[…]] is open in a legal page
```

- The texts of both languages are in `site/texts.json`, with the same names in each; the page is
  `site/page.html`, the legal pages are in `site/legal/`.
- The page says what the **released** version does, as the wiki does. The version, its day and
  the download addresses come from the release's `latest.json`.
- For search engines and shared links the build writes `sitemap.xml`, `robots.txt` and the facts in
  each start page's head; the pictures for shared links are `img/preview-<language>.jpg` (1200 × 630).
- Cloudflare would hide the mail addresses behind a script the page does not allow; the
  `<!--email_off-->` around them keeps them readable. Leave it there.

**How a change gets onto the page.** Nothing is copied to the server by hand.

1. *With a release, by itself.* Publishing the draft runs `.github/workflows/website.yml`: it builds
   `site/` of `dev` for the newest release (`--final`, and every download must be in the release)
   and puts the result on the branch `website`. Whatever else has changed in `site/` on `dev` goes
   out with it.
2. *Other changes:* commit and push them on `dev`, then Actions ▸ Website ▸ Run workflow, or
   `scripts/publish-website.sh` from a clone.

The server looks at the branch every ten minutes (`site/server/fetch.sh`). GitHub has no access to
the server: there is no key and no open port for it. The fetching runs as a user of its own,
`queskat-site`, who may write two folders under `/srv/queskat-site`, and it takes plain files only
and no page with a `[[…]]` part. Whether it ran: `journalctl -t queskat-site` on the server.

**The container** (`site/server/`) is an nginx without rights and without write access that keeps
no log. It has no port on the server, and its only network is closed: from it neither the server
nor the internet nor another service can be reached. The server's Cloudflare Tunnel is in that
network, as an external one in its own compose file; the page is never put into the network of the
server's other services. A change to these files does not get there by itself (`hetzner` is the name
in the SSH configuration):

```
rsync -rtp --delete site/server/ hetzner:/root/queskat-site/
ssh hetzner sh /root/queskat-site/install.sh
```

After a change to the container or its network, check that every line says `shut`:

```
ssh hetzner 'docker exec -i queskat-site-web-1 sh' <<'E'
for z in 1.1.1.1:443 157.90.29.50:22 172.17.0.1:22 172.18.0.1:22 169.254.169.254:80 mein-server-tunnel-1:20241; do
  nc -z -w 3 ${z%:*} ${z#*:} 2>/dev/null && echo "OPEN $z" || echo "shut $z"
done
E
```

nginx itself is kept up to date by `site/server/update.sh`, on Sundays at 04:20 (UTC).

## Running it while developing

Building and testing are in the README ("Building it yourself"). Beyond that:

- **In a browser**, against the real Rust code (for development and browser automation; localhost
  only, one document, never shipped):

  ```
  cargo run -p queskat-suites --bin bridge -- --document /path/to/file.md \
      --backend openai-compatible --base-url http://localhost:11434/v1 --model gemma3:4b
  (cd ui && npm run dev)                  # then open http://localhost:1420
  ```

- **Without a model:** `QUESKAT_BACKEND=fake:/path/to/script.json QUESKAT_OPEN=/path/to/file.md`
  (the script's form is in `crates/backends/src/fake.rs`).
- **Settings in another folder** (for tests and trials): `QUESKAT_SETTINGS=/some/folder`.
- **Whether a model keeps to the rules** (declines to ghostwrite, marks AI text, invents no
  references) is tested per model by `suites/behaviour`; the results ship in `tested-models.json`
  and the window shows every other model as "untested":

  ```
  QUESKAT_API_KEY=… cargo run -p queskat-suites --bin behaviour -- \
      --backend openai-compatible --base-url http://localhost:11434/v1 --model qwen3.5:9b [--record]
  ```

## What a further language needs

The editor has English and German. Nothing is prepared for a third; this is the list of what one
would touch, written down so that nobody has to find it by search (#67). The four kinds of
language are set apart in the settings, and each has its own places:

- **The window's own words.** A folder `ui/src/i18n/<language>/` with the same files as `en/`, and
  one line in `LANGUAGES` in `ui/src/i18n/index.ts`; the compiler names every entry that is
  missing. Among them is `said.ts`: one sentence for each report the Rust side makes by name
  (`fixtures/said.json` lists them, `ui/src/said.test.ts` names the ones a language lacks).
  `Preferences::within_limits` in `crates/app/src/preferences.rs` holds `interface_language` to
  `system`, `en`, `de` and needs the new word. The menu at the top of the screen is the system's
  standard one and English in every language.
- **The language the author writes in.** `writing_language` (the same list in
  `preferences.rs`, and for a project in `set_overrides` in `crates/app/src/lib.rs`). The spelling
  check goes by it (`ui/src/editor.ts`), the export tells pandoc (`lang:` in
  `crates/app/src/export.rs`, which knows `de-DE` and `en-US`), the AI is told which language the
  document is in (`crates/core/src/contract.rs`), and the plan has a template per language
  (`crates/core/src/scope.rs`, `is_german`). The window reads it as `'en' | 'de'` in several
  places (`ui/src/App.tsx`, `ui/src/plan.tsx`).
- **The language the AI answers in.** `ai_language`, handed to the turn as
  `queskat_core::turn::Languages`. It is a pair of `Lang`, and `Lang` has two members.
- **The disclosure.** `queskat_core::disclosure::Lang` (`En`, `De`) and every sentence of
  `crates/core/src/disclosure.rs` in both. A third language is added under `Profile::Editor`
  only: the plugin's profile is frozen (`fixtures/goldens` holds its output, and CI compares). The dialog offers the two
  (`ui/src/dialogs.tsx`).

And besides those: the experts that come with the editor (`crates/core/src/personas.rs`, English
and German), the terms of use and the privacy statement (`docs/TERMS.md` and its three siblings,
read by `crates/app/src/terms.rs` and `usage.rs`, which choose by `"de"` or not), and the user
guide in the wiki with its pictures.

What stays English whatever the window shows: the AI log and what is kept in it (an answer, the
reason it was cut off), the technical log, the experts' names in the log and the disclosure, and
what a program or a provider said itself, which a report passes on as it came.

## Where a document's data lives

For `thesis.md`: the folder `.queskat/thesis.md/` beside it holds the log
(`ai-log/YYYY-MM.jsonl`), snapshots, the AI's notes, the disclosure and the last reference check,
so the record travels with the text. (`.cowriting` is the folder's old name and is still read.)
An export or a preview writes nothing into it: what pandoc needs besides the document goes to
temporary files.

Per-project settings (experts, plan, bibliography files, linked background files, the layout of
its exports) are in the editor's configuration folder under `projects/<file name>-<fingerprint>/`,
beside the one `settings.json`; layouts kept under a name are in `layouts/` there.

What is typed and not saved is kept in that folder too, as `unsaved.txt` (`app::unsaved`): the
window hands it over every five seconds while it holds unsaved changes, a save removes it, and a
copy found when the document is opened is offered to the author. It is never beside the document,
because the author did not save.

A project of several files is a file `<name>.queskat.json` beside them that lists them
(`core::project_file`, `app::project_files`; `.cowriting.json` is the old ending). A document it
lists has its shared settings in `projects/project-<id>/` (`Sidecar::settings_dir`) and only its
plan in its own folder (`Sidecar::own_dir`); log, notes and snapshots stay per document in
`.queskat`. `project_files::whole` joins the files into one text for an export of the whole
project, and `Session::whole_record` reads all their logs for its disclosure, kept in
`.queskat/<project file>/`.

API keys are in the system's key store only, under a service name taken from the app's
identifier, so the dev app and the alpha do not share keys. An entry is named by the kind
of provider and the address the key is for (`crates/app/src/keys.rs`), and a key is handed out for that
address alone. Which addresses may be reached without encryption is judged in `crates/backends/src/address.rs`,
and in `ui/src/address.ts` while an author types; `fixtures/addresses.json` holds both to the same.

## Layout of the code

- `crates/core`: log, guard, stats, disclosure, the turn loop. No window, no network.
  A document is markdown or LaTeX, by its file's name (`words::Format::of`); `latex.rs` reads LaTeX
  as far as the editor needs it (comments, headings, citations, the words `texcount` would count),
  and follows a document through the files it takes in (`latex::whole`: the main file and its
  `\input`s, looked for from the main file's folder as LaTeX does).
  `count_words` is the plugin's count and stays as it is; the window's count is `count_text_words`.
  `report.rs` is the form of an expert's answer: the rules the model is told, the reader of the
  points, and what the author said of each. The log keeps the points with the answer and one
  `point` entry per word on a point; the annotation of the whole answer is never written but
  follows on reading (`report::settled` in `Log::read`).
  `part.rs` is a review of a part of the document: the sections with their lines, and the part
  the author marked. The question's log entry keeps it under `part`; a part sent alone is all
  `read_document` and `search_document` give of the open document.
  `said.rs` is what the Rust side reports (errors about files, providers, export): a `Said` is
  made with `said!("part.what-it-says", "English with {value}.", value = …)` and handed on as
  `Result<_, Said>`. The window says it in its language from `ui/src/i18n/<language>/said.ts`
  (`ui/src/said.ts`). After adding or changing one, `UPDATE_SAID=1 cargo test -p queskat-core --test said`
  writes `fixtures/said.json`, and the window's test then names the sentence each language lacks.
  A plain `String` error still works and is shown in English; many are left (#67).
- `crates/backends`: the Claude API, OpenAI-compatible APIs, Claude Code, a scripted stand-in, and the lookups
  at Crossref and in Zotero.
- `crates/app`: one open document, as the window uses it; the export through pandoc. `build.rs`
  builds a LaTeX document's PDF with the LaTeX installed on the computer (latexmk, else the engine
  with BibTeX or Biber, or Tectonic), beside the main file; its head says what it never does
  (install, fetch, set TeX's variables). Its tests in `tests/latex.rs` build real documents and
  are passed over where there is no pdfLaTeX. The hints on a LaTeX text are `crates/core/src/latexcheck.rs` (the editor's own rules, on the
  open file) and `Session::latex_hints`, which gives them what the other files and the
  bibliography hold and adds ChkTeX's remarks (`build::chktex`). `latex_here` in it looks for a LaTeX and starts it
  once, for the dialog that opens at the first LaTeX document where none works; where programs
  are looked for, and the folder an author names for their LaTeX, is `program_dirs` in
  `export.rs`. `begin.rs` makes what the dialog "New" asks for: a single
  document, or a project in a folder of its own (a LaTeX project is `main.tex` with its chapters
  taken in by `\input`, a markdown project its chapters and a `.queskat.json`); it writes over
  nothing that is there. `disk.rs` is the
  document's file as others may write it too: its line endings are kept, and a save never writes
  over what came from outside. `git.rs` commits, pulls, merges and pushes through the git installed on the
  computer; its head says what it never does (force, rewrite, reset, stash, add everything). A pull
  and a merge write the document's file too, and the window then loads it as any change from
  outside; a conflict is read from git's marks in the file and solved by writing the file anew. Its
  tests (`tests/git.rs`) make their own repositories and need git. `child.rs` is the one way
  git and LaTeX are run: in a group of their own, so that a stop reaches what they started, and never waited for
  without end. `trust.rs` finds the programs a repository's own settings and hooks name; until the author said
  that they trust it, `Session::git_root` refuses, and every step of git goes through that. A command of the window that can take long does its work through `apart` in
  `src-tauri/src/main.rs`; the head of that function says which commands stay on the main thread and why.
  `usage.rs` is everything the editor tells its maker, and only with consent: the three messages
  (a sign of use, a session's figures, the functions used), what is counted for them while the
  editor is open, and the fixed list `FEATURES` of functions that can be counted at all
  (`ui/src/features.ts` is the same list; a test holds them together, and a new function to count
  is added to both and to the server's check). The window says what was used through the same
  call as the technical log (`record_seen`: `seeUse`, `seeView` and every command in
  `ui/src/diagnostics.ts`). `sealed.rs` seals each message for the server's public key; `terms.rs`
  is the agreement to the terms of use.
- `src-tauri`: the window's commands, settings, key store. Its icons are made from `branding/`
  (see `branding/LIESMICH.md`).
- `ui`: editor and panels (TypeScript, React, CodeMirror). No file or network access.
- `suites`: the behaviour rules (`suites/behaviour/cases.json`) and the runner that asks real
  models whether they keep to them; results go to `tested-models.json`. Its `bridge` binary is
  the Rust side of the window in a browser.
- `fixtures/goldens`: the plugin's own output over `fixtures/`, which the core must reproduce
  byte for byte. `scripts/make-goldens.py --plugin <plugin repo> [--check]` regenerates or checks them.
- `branding`: the logo in every size, the app icons and favicons.

## The maker's server

Usage figures go to a small service of the maker's own, which is not in this repository: the
private repository `dozwa/usage-server` (its README says how it is run). One instance for each
product on the maker's server at Hetzner, behind a Cloudflare Tunnel; QuesKat's is
`https://usage-queskat.dorianzwanzig.de/usage`, which is `SERVER` in `crates/app/src/usage.rs`.

- It opens a sealed message with its private key, checks it field by field against the three
  messages `usage.rs` builds, and keeps it with the day it came: no internet address, no time of
  day. **A change to a message here needs the same change in the server's `src/message.rs` first**,
  or the server refuses what the editor sends and the figures wait on the author's computer.
- The key the editor seals for is `KEY` in `crates/app/src/sealed.rs`. A new key is made on the
  server; the server goes on opening messages for the old one while older versions may send.
- It keeps messages for 365 days and encrypted backups for 14 more; a report of counts goes to
  the maker by mail once a week. The privacy statement names all of this and must be changed
  with it (`RELEASING.md`).
- `QUESKAT_USAGE_SERVER=http://127.0.0.1:<port>/usage` makes the dev app send to a copy of the
  service on this computer instead. Without it the dev app sends to the real server, as version
  `…-dev`, once its author agreed in it.

