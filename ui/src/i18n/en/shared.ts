export const shared = {
  /** What the four classifications mean, in the words the buttons use (the plugin's `USE_LABELS`). */
  use: {
    adopted: { button: '✓ used', meaning: 'as suggested' },
    adapted: { button: '✎ changed', meaning: 'in your own way' },
    rejected: { button: '✗ not used', meaning: 'decided against it' },
    info: { button: 'ℹ info', meaning: 'only informed you' },
  },
  /** The form of a report: how many points, from which weight on, how much each says. */
  report: {
    extent: { name: 'How many points', few: 'the 3 that matter most', several: 'up to 7', all: 'all that is noticed' },
    threshold: { name: 'From which weight on', major: 'major problems only', medium: 'major and medium problems', all: 'minor problems and observations too' },
    detail: { name: 'How much a point says', finding: 'the finding', why: 'the finding and why it matters', hint: 'the finding, why it matters, and a hint' },
  },
  /** Lines of the document, as ranges counted from 1: "lines 40–88, 120". */
  lines: (ranges: [number, number][]) => `${ranges.length === 1 && ranges[0]![0] === ranges[0]![1] ? 'line' : 'lines'} ${ranges.map(([from, to]) => (from === to ? `${from}` : `${from}–${to}`)).join(', ')}`,
  /** A part of the document a review covers: its lines, and the sections marked. */
  part(part: { ranges: [number, number][]; sections: string[] }): string {
    return part.sections.length === 0 ? this.lines(part.ranges) : `${this.lines(part.ranges)} (${part.sections.join('; ')})`
  },
  modelUntested: 'Untested model: it may not keep to the assist-only rules. Everything it says is logged all the same, and it cannot change your text.',
  modelFailed: 'This model did not keep to the assist-only rules when tested. Everything it says is logged all the same, and it cannot change your text.',
  /** The button that opens and closes the rest of an explanation. */
  more: 'More',
  less: 'Less',
  /** The link at the end of an opened explanation, to the page of the user guide that goes on from there. */
  inGuide: 'In the guide',
  inGuideTitle: 'Opens the page of the user guide in your browser (github.com)',
  close: 'Close',
  /** A sign of work: how far it is, and the way to end it. */
  doneOf: (done: number, total: number) => `${done} of ${total}`,
  stop: 'Stop',
}
