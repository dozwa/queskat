import type { said as pattern } from '../en/said'

// Was die Rust-Seite meldet, auf Deutsch: ein Satz je Name aus `fixtures/said.json`, mit denselben
// Werten in geschweiften Klammern wie der englische Satz dort.
export const said: typeof pattern = {
  'window.no-document': 'Es ist kein Dokument geöffnet.',
  'keys.not-stored': 'Der Schlüssel konnte nicht im Schlüsselspeicher des Systems abgelegt werden: {why}',
}
