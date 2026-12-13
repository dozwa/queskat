# Alpha, beta, 1.0

Written on 2026-12-13. This page says what "alpha", "beta" and "1.0" mean for QuesKat and what has
to be true before the word changes. QuesKat is an **alpha** now. The stages, the promises and the
way of deciding are those of its sibling Lamella (`docs/reifegrad.md` there, with the sources they
were taken from), so that the same word means the same in both; the criteria are QuesKat's own.

- **Alpha** answers one question: are the functions complete?
- **Beta** means complete in scope and in the hands of people outside the project. It answers
  whether what is there is right and holds.
- **1.0** means that everything the beta brought up is settled.

A stage is a promise to those who use the editor, not a praise of it.

## When

| Stage | Aim |
|---|---|
| Alpha | until March 2027 |
| Beta | from April 2027 |
| 1.0 | October 2027, six months after the beta began |

The dates are the aim; the criteria decide. If one is open on the day, the change waits, or the
criterion is changed here, with the reason. None is dropped in silence.

## What each stage promises

| | Alpha (now) | Beta | 1.0 |
|---|---|---|---|
| For whom | those who want to try it and say what is missing | authors who write a real text with it | everyone |
| Documents, logs and projects | every version opens older ones; not promised | promised and tested: every version opens what any version since the first beta wrote | as in the beta, for good |
| The disclosure | its wording and layout may change | changes only where it is wrong or a rule asks for it, and the changelog says so | as in the beta |
| Functions | come and change | new ones only marked as "experimental"; what is there does not change without need | stable |
| Reports of faults | are read | answered within a week; lost text, a lost log or a wrong disclosure goes before all else | as in the beta |
| Releases | several a day are possible | one a week at most, except for lost data or security | as needed |

## The trial in the alpha

- One run is one real text, written by one person with the released app, from "New…" to the export
  and the disclosure. The person notes what is missing and what held them up.
- The runs are independent: different people, who do not work on the editor and do not guide each
  other.
- After **three** such runs the scope counts as tried. What they report as missing is built or
  expressly declined; faults are collected and mended by their weight.

## From alpha to beta

All of these have to be true. What is marked as "experimental" does not count; nothing is so far.

**Scope**

- [ ] Three independent runs are finished, and what they reported as missing is built or expressly
  declined.

**Data**

- [ ] `fixtures/stored/` holds a project from every version that changed what is stored, and from
  the last alpha, and a test opens each with the current version and finds everything still
  there. (So far: v0.1.0 only.)
- [ ] No open fault by which text, a log or a project's settings are lost.

**The disclosure is right**

- [ ] The disclosure of one real text was checked by hand against its log, entry by entry.
- [ ] Chats kept outside the editor were imported from real exports of ChatGPT and Claude.ai, and
  stand rightly in the disclosure (#65).
- [ ] The testers were asked what their journals and universities require, and the disclosure
  gives it, or this page says what it does not give (#65).
- [ ] No open fault by which the disclosure says something wrong or leaves something out.

**In use**

- [ ] One real project of several chapters was written and exported in the app (#66).
- [ ] On Windows and on Linux a person went through it once at the computer: install, first start
  with its questions, write, ask, export, update.
- [ ] The update from inside the app worked on all three systems over two versions in a row (#62).
  What a `.deb` can do is known and said.

**Around it**

- [x] The terms of use and the privacy statement are no drafts (in force since 2026-12-11; no
  lawyer has looked at them).
- [ ] The wiki describes the released state, with current pictures.
- [ ] The main ways (write, ask, classify, export) were gone through once with the keyboard alone
  and once with VoiceOver; what does not work is in the list in `docs/INTERFACE.md`.
- [ ] `SECURITY.md` says how to report a weakness.
- [ ] The release tools know a beta. Today `scripts/set-version.py` refuses `-beta`,
  `scripts/release.py` always makes `-alpha`, `.github/workflows/release.yml` would publish a beta
  as a full release and not as a pre-release, and the window and the README say "alpha".

Wished for, and no condition: a signed installer for Windows. Without it SmartScreen warns
(`RELEASING.md`).

The first beta is **0.9.0** (`0.9.0-beta`).

## From beta to 1.0

- [ ] Everything reported during the beta is settled or expressly declined.
- [ ] Three months without a fault that lost data or made a disclosure wrong.
- [ ] At least three people outside the project have handed in a text with a disclosure from QuesKat.
- [ ] Nothing that matters is still "experimental": it is tried, or it is gone.

The beta is laid out for six months. If 1.0 is not reached by then, this page is revised; the beta
is not prolonged in silence.
