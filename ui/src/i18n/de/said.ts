import type { said as pattern } from '../en/said'

// Was die Rust-Seite meldet, auf Deutsch: ein Satz je Name aus `fixtures/said.json`, mit denselben
// Werten in geschweiften Klammern wie der englische Satz dort.
export const said: typeof pattern = {
  'build.file-missing': 'Das Dokument bindet {file} ein, und diese Datei ist nicht da. LaTeX sucht Dateien vom Ordner der Hauptdatei aus ({main}).',
  'build.files-missing': 'Das Dokument bindet {files} ein, und diese Dateien sind nicht da. LaTeX sucht Dateien vom Ordner der Hauptdatei aus ({main}).',
  'git.branch-follows-none': 'Der Branch {branch} folgt noch keinem Branch auf dem Server. Pushen Sie ihn einmal im Terminal mit `git push -u origin {branch}`; danach synchronisiert ihn der Editor.',
  'git.not-installed': 'git ist auf diesem Computer nicht installiert, deshalb kann der Editor weder committen noch synchronisieren. Installieren Sie es von git-scm.com und öffnen Sie das Dokument dann erneut.',
  'git.server-not-reached': 'Der Server war nicht zu erreichen: {why}',
  'git.untracked-without-commit': 'Die Build-Dateien sind aus der Versionierung genommen, aber der Commit kam nicht zustande: {why}. Committen Sie mit git, oder holen Sie sie mit `git reset` zurück.',
  'keys.not-stored': 'Der Schlüssel konnte nicht im Schlüsselspeicher des Systems abgelegt werden: {why}',
  'linked.pdf-without-text': '{file} enthält keinen Text: Es ist vielleicht ein Scan. Hintergrunddateien brauchen Text, den der Editor lesen kann.',
  'linked.without-text': '{file} enthält keinen Text.',
  'outside.too-many-files': 'Eine Angabe fasst höchstens {most} Dateien.',
  'states.not-kept': 'Das Dokument ist gespeichert, aber sein Stand konnte nicht zum Zurückgehen aufbewahrt werden: {why}',
  'window.no-document': 'Es ist kein Dokument geöffnet.',
}
