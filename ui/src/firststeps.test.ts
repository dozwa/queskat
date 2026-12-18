import { expect, test } from 'vitest'
import { STEPS, type Seen, WORDS, cornerFor, hasHeading } from './firststeps'
import { de } from './i18n/de'
import { en } from './i18n/en'

const card = { width: 400, height: 340 }
const window = { width: 1389, height: 835 }

test('the card of the first steps keeps off the buttons it speaks about and off the lines being written', () => {
  // nothing to keep free: bottom left, where it does not cover the side panel
  expect(cornerFor(card, window, [])).toBe('left bottom')
  // the two buttons of the start page lie where the card would: it goes to the right
  const open = { left: 312, top: 505, right: 520, bottom: 547 }
  const create = { left: 529, top: 505, right: 691, bottom: 547 }
  expect(cornerFor(card, window, [open, create])).toBe('right bottom')
  // buttons in the bar at the top are not in its way
  expect(cornerFor(card, window, [{ left: 874, top: 70, right: 1107, bottom: 113 }])).toBe('left bottom')
  // in a narrow window the right is taken as well: it goes up
  const narrow = { width: 820, height: 835 }
  expect(cornerFor(card, narrow, [open, create])).toBe('right top')
  // nowhere free: where it always was
  expect(cornerFor(card, { width: 430, height: 420 }, [{ left: 0, top: 0, right: 430, bottom: 420 }])).toBe('left bottom')
  // a few lines at the head of the page leave the card where it is; once the text reaches down to it, it moves aside
  expect(cornerFor(card, window, [{ left: 180, top: 150, right: 860, bottom: 330 }])).toBe('left bottom')
  expect(cornerFor(card, window, [{ left: 180, top: 150, right: 860, bottom: 520 }])).toBe('right bottom')
})

const NOTHING: Seen = { hasDocument: false, words: 0, hasHeading: false, isSaved: false, isReady: false, answers: 0, isSaid: false, tab: 'ask', sawDisclosure: false }
const done = (seen: Partial<Seen>) => STEPS.filter(step => step.isDone?.({ ...NOTHING, ...seen }) === true).map(step => step.id)
const lacking = (seen: Partial<Seen>) => Object.fromEntries(STEPS.flatMap(step => (step.lacks?.({ ...NOTHING, ...seen }) == null ? [] : [[step.id, step.lacks({ ...NOTHING, ...seen })]])))

test('each of the first steps is ticked by what the window sees of the work, and by nothing else', () => {
  expect(done({})).toEqual([])
  const open = { hasDocument: true, isSaved: true }
  expect(done(open)).toEqual(['document', 'save'])
  // the text asked for is a heading and four or five sentences: neither alone is it
  expect(done({ ...open, hasHeading: true, words: WORDS - 1 })).toEqual(['document', 'save'])
  expect(done({ ...open, hasHeading: false, words: 400 })).toEqual(['document', 'save'])
  expect(done({ ...open, hasHeading: true, words: WORDS })).toEqual(['document', 'write', 'save'])
  // typed and not saved
  expect(done({ hasDocument: true, isSaved: false, hasHeading: true, words: WORDS })).toEqual(['document', 'write'])
  expect(done({ ...open, isReady: true })).toEqual(['document', 'save', 'ai'])
  // an answer is not yet a word on what became of it
  expect(done({ ...open, isReady: true, answers: 1 })).toEqual(['document', 'save', 'ai', 'ask'])
  expect(done({ ...open, isReady: true, answers: 1, isSaid: true })).toEqual(['document', 'save', 'ai', 'ask', 'said'])
  expect(done({ ...open, tab: 'log' })).toEqual(['document', 'save', 'log'])
  expect(done({ ...open, sawDisclosure: true })).toEqual(['document', 'save', 'disclosure'])
  // the steps that only show a part have nothing to tick
  expect(STEPS.filter(step => step.isDone === undefined).map(step => step.id)).toEqual(['welcome', 'experts', 'live', 'plan', 'sources', 'export', 'around'])
})

test('a step says what it cannot do without: a document, the AI, or an answer to speak of', () => {
  const needDocument = ['write', 'save', 'ask', 'said', 'log', 'disclosure', 'experts', 'live', 'plan', 'sources', 'export']
  expect(lacking({})).toEqual(Object.fromEntries(needDocument.map(id => [id, 'document'])))
  expect(lacking({ hasDocument: true })).toEqual({ ask: 'ai', said: 'answer' })
  expect(lacking({ hasDocument: true, isReady: true })).toEqual({ said: 'answer' })
  // an answer that is there can be spoken of, whatever became of the set-up since
  expect(lacking({ hasDocument: true, answers: 1 })).toEqual({})
})

test('a heading is one of markdown or a chapter or section of LaTeX, not a number sign somewhere in a line', () => {
  for (const text of ['# Title', 'First.\n\n## What I work on\n\nMore.', '   ### Indented a little', '\\section{Methods}', '\\chapter*{Intro}', 'x\n\\subsubsection{Deep}']) expect([text, hasHeading(text)]).toEqual([text, true])
  for (const text of ['', 'No heading here.', 'Issue #12 is open', '#hashtag', '##', '## ', '    # code, four spaces in', '\\section{}', '\\textbf{bold}', '---\ntitle: First text\n---\n\nWords.']) expect([text, hasHeading(text)]).toEqual([text, false])
})

test('every step has its words in both languages: what to do, and for a task what is good to know and what it says when done', () => {
  for (const [language, words] of [['en', en.firstSteps.steps], ['de', de.firstSteps.steps]] as const) {
    expect(Object.keys(words)).toEqual(STEPS.map(step => step.id))
    for (const step of STEPS) {
      const { title, text, more, done } = words[step.id]
      const isTask = step.isDone !== undefined
      expect([language, step.id, title !== '', text !== '', done !== '', isTask ? more !== '' : true]).toEqual([language, step.id, true, true, isTask, true])
      // the second level of a task's explanation ends at a page of the guide
      expect([language, step.id, step.guide !== undefined]).toEqual([language, step.id, isTask])
    }
  }
  // what is sent is said at the one step that sends
  expect(STEPS.filter(step => en.firstSteps.steps[step.id].sent !== '').map(step => step.id)).toEqual(['ask'])
  expect(STEPS.filter(step => de.firstSteps.steps[step.id].sent !== '').map(step => step.id)).toEqual(['ask'])
})
