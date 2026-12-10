# Backlog

Asked for, not built, in no order. What is planned for which week is in `ROADMAP.md`.

- **German, what is left** (#67). What the app itself reports is said in German now, report by
  report (`crates/core/src/said.rs`). Three kinds of words are still English in a German window.
  The menu at the top of the screen (File, Edit, View) is the system's standard one. In the
  Sources tab, why a bibliography file or a reference style cannot be used, and what a check at
  Crossref could not do, are parts of sentences made in the core and kept in the check's result.
  And the reason an answer was cut off is written into the answer as the log keeps it. The log and
  the disclosure keep the experts' English names, so a log reads the same whatever the window was
  set to.
- **Updates, what is left.** The key for updates is set from 0.2.2 on, and an update was
  fetched and installed in a dress rehearsal on a Mac (`scripts/update-rehearsal.sh`). The workflow
  `Updates` has run: the file editors ask at names 0.2.3 with signed files for the three systems.
  No one has recorded an installed release updating itself to the next, on any of the three
  systems (#62). "Check for Updates…" is in the
  menu at the top of the screen on macOS only; elsewhere it is in Settings under About.
- **More languages.** A language is a folder in `ui/src/i18n` and one line in its `index.ts`; the
  writing language, the AI's language and the disclosure know English and German only.
- **Projects, what is left.** A document moved outside the editor without its `.queskat` folder
  loses its log and its project settings; the editor cannot tell it from a new file. A scanned PDF
  cannot be linked (no text recognition). The look and the shortcuts are the same for all projects.
  In a project of several files one file cannot set a shared setting differently for itself; an export of the whole takes the first file's front
  matter and does not shift the levels of headings (#26).
  Its shared settings are found by the id in the project's file, so two copies of that file share them.
