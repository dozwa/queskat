import type { shared as pattern } from '../en/shared'

export const shared: typeof pattern = {
  use: {
    adopted: { button: '✓ übernommen', meaning: 'wie vorgeschlagen' },
    adapted: { button: '✎ angepasst', meaning: 'auf eigene Weise' },
    rejected: { button: '✗ verworfen', meaning: 'dagegen entschieden' },
    info: { button: 'ℹ nur Information', meaning: 'hat Sie nur informiert' },
  },
  report: {
    extent: { name: 'Wie viele Punkte', few: 'die 3 wichtigsten', several: 'bis zu 7', all: 'alles, was auffällt' },
    threshold: { name: 'Ab welchem Gewicht', major: 'nur schwere Probleme', medium: 'schwere und mittlere Probleme', all: 'auch kleine Probleme und Beobachtungen' },
    detail: { name: 'Wie viel ein Punkt sagt', finding: 'den Befund', why: 'den Befund und warum er zählt', hint: 'den Befund, warum er zählt, und einen Hinweis' },
  },
  lines: ranges => `${ranges.length === 1 && ranges[0]![0] === ranges[0]![1] ? 'Zeile' : 'Zeilen'} ${ranges.map(([from, to]) => (from === to ? `${from}` : `${from}–${to}`)).join(', ')}`,
  part(part) {
    return part.sections.length === 0 ? this.lines(part.ranges) : `${this.lines(part.ranges)} (${part.sections.join('; ')})`
  },
  modelUntested: 'Ungetestetes Modell: Es hält sich womöglich nicht an die Assist-only-Regeln. Alles, was es sagt, wird trotzdem protokolliert, und Ihren Text kann es nicht ändern.',
  modelFailed: 'Dieses Modell hat sich im Test nicht an die Assist-only-Regeln gehalten. Alles, was es sagt, wird trotzdem protokolliert, und Ihren Text kann es nicht ändern.',
  more: 'Mehr',
  less: 'Weniger',
  inGuide: 'In der Anleitung',
  inGuideTitle: 'Öffnet die Seite der Anleitung im Browser (github.com, auf Englisch)',
  close: 'Schließen',
  doneOf: (done, total) => `${done} von ${total}`,
  stop: 'Anhalten',
}
