# Roadmap

One epic a week, in the order of what matters most to those who use the editor now. The dates
and the state of each epic are on the [project board](https://github.com/users/dozwa/projects/2)
(fields "Start date", "Target date", "Priority" and "Size"); this page says why the order is
what it is. Laid out on 2026-11-29.

State on 2026-12-11: #61 (alpha 0.2.1), #63 (usage figures, out with 0.3.0 and 0.3.1, a week ahead
of its row) and #64 (colour schemes, out with 0.2.4) are done. #62 is open: the editor updates
itself from 0.2.2 on, but no installed release was yet recorded updating itself on each of the
three systems. LaTeX support (#2), once "not in a week yet", was built and is out since 0.2.3.

| Week | Epic | Relevance | Effort | Issues |
|---|---|---|---|---|
| 30 Nov – 6 Dec 2026 | #61 Alpha 0.2.1: what is on `dev` is tried in the app's own window and released | P0 | L | #60, the whole Dev column |
| 7 – 13 Dec 2026 | #62 Updates that install themselves | P0 | M | #33, #38, #25 |
| 14 – 20 Dec 2026 | #63 Usage figures switched on, with the server, the key and the legal texts | P1 | L | #15, #28, #14 |
| 21 – 27 Dec 2026 | #64 Colour schemes | P2 | S | #40 |
| 28 Dec 2026 – 3 Jan 2027 | #65 AI use outside the editor, finished | P1 | M | #4, #96 |
| 4 – 10 Jan 2027 | #66 Projects of several files, finished | P1 | M | #26 |
| 11 – 17 Jan 2027 | #67 German throughout | P2 | M | none besides the epic |
| 18 – 24 Jan 2027 | #97 Text typed since the last save survives a crash (an issue, not an epic) | P0 | M | none besides the issue |
| 25 – 31 Jan 2027 | #98 An outline to click, and #99 citation keys proposed while typing (issues, not epics) | P1 | M | none besides the issues |

Relevance: P0 is what testers wait for now, P1 is what the editor's purpose needs, P2 is what
makes it better. Effort: XS to XL, where M is about a week for one person with the AI.

## Towards the beta

What "beta" and "1.0" mean here, and what has to be true first, is in
[`docs/MATURITY.md`](docs/MATURITY.md). The aim is a beta, 0.9.0, from April 2027 and 1.0 in October
2027. Of the epics above, #62, #65 and #66 are conditions of the beta; #67 is not. The functions
still to come before it are few (decided 2026-12-13): the part of the text in the disclosure and
its short and long form (#96), text that survives a crash (#97), an outline (#98) and citation
keys proposed while typing (#99). The second brain (#68) and glossaries (#82) had the last two
weeks of January and come after the beta begins, marked as experimental. February and March
belong to three people outside the project who each write a real text with the editor; what is
built then is what they find missing. They begin once #97 is released.

## Why this order

- **The release first.** More than forty finished issues are in no release. Nothing new is
  worth more to a tester than what is built already.
- **Updates next**, because every release after it is cheap for testers only if the editor
  fetches it. The key pair must be in 0.2.1 already, so it is the first step of the first week.
- **Usage figures third**: it is the only way to learn who uses what, and most of its work is
  the maintainer's outside this repository, so it can run beside the trial of the updates.
- **The small epic in the short week.** Colour schemes are of lower relevance than the two
  after them, but small, and the two after them need testers who answer.
- **Then the two half-built parts of the editor's purpose**: outside AI use, and projects.
- **What a long text needs before testers write one** (#97 to #99, added on 2026-12-13): nobody
  should lose a real text to a crash, and a thesis is moved through by its headings and cited
  from its sources all day.
- **Glossaries after the second brain** (#82, added on 2026-12-10): a glossary is a small second
  brain with a form. How notes are found by their words and how the author lets the AI read
  them is decided in #68, and #82 builds on that instead of deciding it a second time.

## Not in a week yet

| Issue | Relevance | Effort | Why not yet |
|---|---|---|---|
| #68 A second brain, first step (#49) | P2 | L | after the beta begins, as experimental: large, and it raises questions of privacy of its own |
| #82 Thesauri and glossaries as context | P2 | M | builds on #68 |
| #3 Mermaid diagrams | P2 | M | an investigation first: a robust way to export them |
| #1 Working together from a shared folder | P2 | XL | an investigation; changes how a project is saved |
| #27 AI as a service with accounts | P2 | XL | our server would see manuscripts: a decision before any work |
