// What the Rust side reports, said in the window's language.
//
// A report comes as its name, its values and its English sentence (`crates/core/src/said.rs`). The
// language's `said` has the sentence for the name, with `{value}` where a value goes; a value can be
// a report itself. English has no such list: its sentences are the ones the reports bring along.
// A report without a name, or one the language has no sentence for, is shown in English.
import { m } from './i18n'

export type Said = { name: string; values: Record<string, string | Said>; english: string }

const isSaid = (e: unknown): e is Said => typeof e === 'object' && e !== null && typeof (e as Said).english === 'string' && typeof (e as Said).name === 'string'

/** What went wrong, as the author reads it: a report in the window's language, anything else as the text it is. */
export function sayReport(e: unknown): string {
  if (typeof e === 'string') return e
  if (e instanceof Error) return e.message
  if (!isSaid(e)) return String(e)
  const sentence = m.said[e.name]
  if (sentence === undefined) return e.english
  return sentence.replace(/\{([a-z_]+)\}/g, (place, key: string) => {
    const value = e.values?.[key]
    return value === undefined ? place : sayReport(value)
  })
}

/** The same in English whatever the window shows: for the technical log, which is read by the editor's maker. */
export const inEnglish = (e: unknown): string => (isSaid(e) ? e.english : typeof e === 'string' ? e : e instanceof Error ? e.message : String(e))
