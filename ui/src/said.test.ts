import { afterEach, expect, test } from 'vitest'
import listed from '../../fixtures/said.json'
import { LANGUAGES, setLanguage } from './i18n'
import { inEnglish, sayReport } from './said'

afterEach(() => setLanguage('en'))

const places = (sentence: string) => [...sentence.matchAll(/\{([a-z_]+)\}/g)].map((place) => place[1]).sort()

test('every language but English has a sentence for every report the editor makes, with the same values', () => {
  const reports: Record<string, string> = listed
  expect(Object.keys(LANGUAGES.en.messages.said), 'English sentences come with the reports').toEqual([])
  for (const [id, language] of Object.entries(LANGUAGES)) {
    if (id === 'en') continue
    expect(Object.keys(language.messages.said).sort(), `${id}: one sentence for each name in fixtures/said.json, and no other`).toEqual(Object.keys(reports).sort())
    for (const [name, english] of Object.entries(reports)) expect(places(language.messages.said[name] ?? ''), `${id}: the values of ${name}`).toEqual(places(english))
  }
})

test('a report is said in the language of the window, with its values and the reports inside it', () => {
  const inner = { name: 'window.no-document', values: {}, english: 'No document is open.' }
  const report = { name: 'keys.not-stored', values: { why: inner }, english: "The key could not be put into the system's key store: No document is open." }
  expect(sayReport(report)).toBe(report.english)
  setLanguage('de')
  expect(sayReport(report)).toBe('Der Schlüssel konnte nicht im Schlüsselspeicher des Systems abgelegt werden: Es ist kein Dokument geöffnet.')
  expect(inEnglish(report)).toBe(report.english)
  // what a program or the system said is passed on as it came
  expect(sayReport({ ...report, values: { why: 'Zugriff verweigert (os error 5)' } })).toBe('Der Schlüssel konnte nicht im Schlüsselspeicher des Systems abgelegt werden: Zugriff verweigert (os error 5)')
})

test('a report without a name, one this language has no sentence for, and a plain text are shown as they come', () => {
  setLanguage('de')
  expect(sayReport({ name: '', values: {}, english: 'pandoc: unknown option' })).toBe('pandoc: unknown option')
  expect(sayReport({ name: 'from.a-newer-editor', values: {}, english: 'Something new.' })).toBe('Something new.')
  expect(sayReport('The disk is full.')).toBe('The disk is full.')
  expect(sayReport(new Error('no connection'))).toBe('no connection')
})
