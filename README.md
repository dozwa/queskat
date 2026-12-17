<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="branding/02_Logo-kompakt_Zeichen/queskat-logo-kompakt-horizontal_dunkel_transparent.png">
    <img alt="QuesKat – Assisted Editor" src="branding/02_Logo-kompakt_Zeichen/queskat-logo-kompakt-horizontal_hell_transparent.png" width="420">
  </picture>
</p>

# QuesKat

A desktop editor for markdown and LaTeX with assist-only AI co-writing. **You write; the AI reads along and
comments.** It gives feedback, asks questions and explains, but it has no way to change your text.
Everything it says is logged, and the log becomes your disclosure of AI use.

QuesKat is the standalone sibling of the [CoWriting plugin for Claude Code](https://github.com/dozwa/claude-cowriting)
and writes the same log format. It was called **CoWriting Editor** until November 2026.

**Website and downloads:** [queskat.dorianzwanzig.de](https://queskat.dorianzwanzig.de/en/) ([Deutsch](https://queskat.dorianzwanzig.de/))

**How to use it:** the [user guide in the wiki](https://github.com/dozwa/queskat/wiki) describes
every feature, with screenshots.

## What it does

- **Ask the AI** about your document: feedback, Socratic questions, structure, language,
  explanations. You classify each answer (used, changed, not used, information only).
- **A party of experts** (Reviewer #2, the Statistics Nerd, …) reviews your text on request or
  live while you write. You can brief them, give them background files and add experts of your own.
- **A log of every exchange**, kept beside your document, and from it a **disclosure of AI use**
  in English or German: a register with every exchange and the part of the text it was about, as
  universities ask for it, or a statement of a few sentences for a journal. AI text that ends up
  in your document is found and listed; AI use outside the editor can be stated, with the chat
  kept as the record, and stands in the same overview.
- **Writing tools:** markdown and LaTeX with buttons, a plan with targets and progress, references
  from Zotero or bibliography files with a check at Crossref, export to PDF and Word.
- **LaTeX as it is:** a `.tex` file, also one of several files, is opened and saved without being
  reformatted. Its PDF is built by the LaTeX on your computer; the editor brings none along.
- **A thesis or a book of several files** as one project: the files in their order, experts,
  sources and background files shared, a title page for the whole, one export and one disclosure
  of all of it. The AI reads the other files only where you allow it, for the project or for
  one question.
- **Commit, pull and push** from the editor, for a document in a git repository, also one shared
  with Overleaf.
- **Colours to choose from**, for light and for dark separately: warm, grey and near-black
  schemes, one for colour blindness and one of high contrast in each, and an accent colour of
  your own for buttons, ticks and the chosen tab.
- **In English or German:** the window, the experts and what the editor reports when something
  goes wrong.
- **Any AI you choose:** Claude (API key or your own Claude Code), a model on your own computer
  (Ollama, LM Studio) where nothing leaves it, or any OpenAI-compatible provider.

## Who it is for

Researchers and students writing **long texts that are their own** and for which they must be able
to say how AI was used: a thesis, a paper, a report or a proposal, where the institution or the
journal expects a disclosure. And anyone revising a draft with critical readers before somebody
else reads it.

It is not for quick notes, for having text written for you (the AI declines, and what it writes
anyway ends up in the disclosure), for reviewing other people's manuscripts or for writing together
(#1).

## Getting it

**The installer.** Download the newest alpha from the [releases page](https://github.com/dozwa/queskat/releases):
macOS (Apple Silicon, signed and notarised), Windows (not signed yet) and Linux (AppImage, deb).
pandoc and Typst for the export come with it. Step by step: [Installing](https://github.com/dozwa/queskat/wiki/Installing),
then [Setting up the AI](https://github.com/dozwa/queskat/wiki/Setting-up-the-AI).

**Building it yourself.** Needs Rust, Node 22.15 or newer, and on Linux the packages Tauri lists
for WebKitGTK.

```
git clone https://github.com/dozwa/queskat.git && cd queskat
cd ui && npm install && cd ..
python3 scripts/fetch-tools.py           # pandoc and Typst for this system, checked against pinned sums
cargo test && (cd ui && npm test)       # the tests
ui/node_modules/.bin/tauri dev          # run it
ui/node_modules/.bin/tauri build        # an unsigned installer for this system
```

What you build is "QuesKat Dev": it installs beside a released QuesKat and keeps its own settings
and keys. More for development (running it in a browser, a scripted stand-in for the AI, testing
how a model behaves, the layout of the code) is in [`DEVELOPING.md`](DEVELOPING.md).

## The branches `main` and `dev`

- **`main`** is the state of the alpha that is out: what the installers on the releases page are
  built from, and what the user guide in the wiki describes.
- **`dev`** is where the work happens. It is ahead of `main` and may hold things that are not
  finished. A merge into `main` makes the next alpha. A dev build can be installed beside the
  alpha to try it: [`README-DEV.md`](README-DEV.md).

How the two are steered is in [`DEVELOPING.md`](DEVELOPING.md), signing and releasing in
[`RELEASING.md`](RELEASING.md).

## What changed

**0.3.4, alpha (December 2026):** the disclosure lists every exchange with the part of the text it
was about, and has a short form for a journal; an API key goes only to the address it was given
for, and nothing goes unencrypted through the internet; git runs a program that a repository names
only after you say that you trust the repository; many faults that could cost text are mended.

**0.3.2 and 0.3.3, alpha (2026-12-13):** text not yet saved survives a crash; an outline of the
headings to click; citation keys proposed while you type; a whole project exports with a page for
each file and a heading over its references.

**0.3.0 and 0.3.1, alpha (2026-12-11):** the editor asks at its first start for agreement to its
terms of use and, separately and freely, whether it may send its maker usage figures: a sign of
use, a session's figures, and which of its functions are used.

**0.2.6, alpha (2026-12-11):** "New…" begins a markdown or LaTeX document or project; the editor
looks for LaTeX on the computer and leads to an installer or links one; hints on a LaTeX text;
"How LaTeX works".

**0.2.4 and 0.2.5, alpha (2026-12-10 and 11):** colour schemes and an accent colour of your own;
a title page for a project of several files; what the app reports in German; how many hints a
live review may bring.

**0.2.3, alpha (2026-12-06):** LaTeX documents, with their PDF built by the LaTeX on the computer;
commit, pull and push from the editor; an expert's answer as a report of single points; a review
of a part of the document.

**0.2.2, alpha (2026-12-02):** the editor updates itself; closing with unsaved changes asks
first; the disclosure lies beside the document, also as a Word file or a PDF.

**0.2.1, alpha (2026-11-30):** the new name QuesKat and its logo; projects of several files;
going back to a saved state with the record of AI use; chats from other AI tools kept in the
record; type and layout of a PDF and a Word file, with a preview and kept layouts; find and
replace, pictures by button, drop and paste, comment out, a count of words and characters;
four tabs in the side panel as standard.

**0.1.0, alpha (2026-11-24):** the first alpha. Ask, classify, log and disclosure; experts and
live review; plan, references and export to PDF and Word; installers for macOS, Windows and Linux.

What `dev` holds beyond the last alpha is at the top of the changelog. Every change in detail: [`CHANGELOG.md`](CHANGELOG.md).

## Privacy and licence

When you ask, your question and your document go to the AI you set up; with a model on your own
computer nothing leaves it. A document in a git repository is pushed to that repository's server
only when you press Push, with the files you chose for the commit.

The editor tells its maker nothing about you or your use of it unless you agree: it asks once,
with nothing ticked, whether it may send a sign of use, a session's figures and counts of the
functions used, never your text. At each start a released version reads one file on GitHub that
names the newest version, which can be switched off. Details: [Privacy](https://github.com/dozwa/queskat/wiki/Privacy-and-what-is-sent-where)
in the wiki, and the privacy statement [`docs/PRIVACY.md`](docs/PRIVACY.md) ([Deutsch](docs/DATENSCHUTZ.md)).

QuesKat is free software under the MIT licence: see [LICENSE](LICENSE). Terms of use:
[`docs/TERMS.md`](docs/TERMS.md) ([Deutsch](docs/NUTZUNGSBEDINGUNGEN.md)). pandoc, Typst and the
built-in reference style keep their own licences: `src-tauri/tools/`.

Found a bug or missing something? "Report a bug" in the editor, or an [issue](https://github.com/dozwa/queskat/issues).
