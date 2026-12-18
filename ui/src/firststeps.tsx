// The first steps: a card that leads a new author through the window by doing. Each step names one
// thing to do (begin a document, write, save, connect the AI, ask, say what became of the answer,
// look at the log, write the disclosure) and is ticked once the window sees it done; the last steps
// only show a part. It is not a dialog over the window: everything stays usable while it is shown,
// and it never holds the author, who can skip a step or end at any time.
import { useEffect, useId, useLayoutEffect, useRef, useState } from 'react'
import type { GuidePage, Writing } from './api'
import { m } from './i18n'
import { More } from './more'
import { Confirmed } from './parts'
import type { Tab } from './preferences'

type StepId = keyof typeof m.firstSteps.steps

/**
 * What the window sees of the author's work. Every tick is read from this and from nothing the
 * card remembers, so first steps begun again know what is done already.
 */
export type Seen = {
  hasDocument: boolean
  words: number
  hasHeading: boolean
  /** A document is open and holds nothing unsaved. */
  isSaved: boolean
  /** The AI is set up. */
  isReady: boolean
  /** How many answers the document's log holds. */
  answers: number
  /** The author said what became of an answer, or of a point of one. */
  isSaid: boolean
  tab: Tab
  /** The disclosure was opened since the first steps began. */
  sawDisclosure: boolean
}

/** Enough words to ask the AI about: four or five sentences. */
export const WORDS = 40

/** What a step cannot do without; the card says so and the step can be skipped. */
type Lack = 'document' | 'ai' | 'answer'

type Step = {
  id: StepId
  /** What is marked while the step is shown (`data-steps` in the window). */
  marks: string
  /** The tab of the side panel the card shows; a step whose task is to open a tab names none. */
  tab?: Tab
  /** Whether the task is done; a step without one only shows a part. */
  isDone?: (seen: Seen) => boolean
  lacks?: (seen: Seen) => Lack | null
  /** The page of the user guide that goes on from the step's "More". */
  guide?: GuidePage
}

const withoutDocument = (seen: Seen): Lack | null => (seen.hasDocument ? null : 'document')

/** The steps in their order. */
export const STEPS: Step[] = [
  { id: 'welcome', marks: '' },
  { id: 'document', marks: 'open', isDone: seen => seen.hasDocument, guide: 'First-steps' },
  { id: 'write', marks: 'write', isDone: seen => seen.hasDocument && seen.hasHeading && seen.words >= WORDS, lacks: withoutDocument, guide: 'Writing-markdown' },
  { id: 'save', marks: 'save', isDone: seen => seen.isSaved, lacks: withoutDocument, guide: 'Files-and-folders' },
  { id: 'ai', marks: 'settings', isDone: seen => seen.isReady, guide: 'Setting-up-the-AI' },
  { id: 'ask', marks: 'panel', tab: 'ask', isDone: seen => seen.hasDocument && seen.answers > 0, lacks: seen => withoutDocument(seen) ?? (seen.isReady || seen.answers > 0 ? null : 'ai'), guide: 'Asking-the-AI' },
  { id: 'said', marks: 'panel', tab: 'ask', isDone: seen => seen.hasDocument && seen.isSaid, lacks: seen => withoutDocument(seen) ?? (seen.answers > 0 ? null : 'answer'), guide: 'Classifying-answers' },
  { id: 'log', marks: 'log', isDone: seen => seen.hasDocument && seen.tab === 'log', lacks: withoutDocument, guide: 'The-AI-log' },
  { id: 'disclosure', marks: 'disclosure', isDone: seen => seen.sawDisclosure, lacks: withoutDocument, guide: 'Disclosure' },
  { id: 'experts', marks: 'panel', tab: 'experts', lacks: withoutDocument },
  { id: 'live', marks: 'panel', tab: 'live', lacks: withoutDocument },
  { id: 'plan', marks: 'panel', tab: 'scope', lacks: withoutDocument },
  { id: 'sources', marks: 'panel', tab: 'sources', lacks: withoutDocument },
  { id: 'export', marks: 'export', lacks: withoutDocument },
  { id: 'around', marks: 'around' },
]

/** Whether the text has a heading: a markdown one, or a chapter or section of LaTeX. */
export function hasHeading(text: string): boolean {
  return /^ {0,3}#{1,6}[ \t]+\S/m.test(text) || /\\(chapter|(sub){0,2}section)\*?\s*\{\s*[^\s}]/.test(text)
}

type Box = { left: number; top: number; right: number; bottom: number }
export type Corner = 'left bottom' | 'right bottom' | 'right top' | 'left top'
const CORNERS: Corner[] = ['left bottom', 'right bottom', 'right top', 'left top']

/** The corner of the window for a card of this size: the first, from bottom left, in which it lies over none of the boxes; bottom left if there is none. */
export function cornerFor(card: { width: number; height: number }, window: { width: number; height: number }, keepFree: Box[]): Corner {
  const at = (corner: Corner): Box => {
    const left = corner.startsWith('left') ? 24 : window.width - 24 - card.width
    const top = corner.endsWith('top') ? 64 : window.height - 52 - card.height
    return { left, top, right: left + card.width, bottom: top + card.height }
  }
  const isOver = (a: Box, b: Box) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom
  return CORNERS.find(corner => !keepFree.some(box => isOver(at(corner), box))) ?? 'left bottom'
}

/** The lines written so far, as far as they are in sight, as one box; nothing while there is no text to see. */
function writtenLines(): Box[] {
  const page = document.querySelector('.page')?.getBoundingClientRect()
  const lines = [...document.querySelectorAll('.page .cm-line')].map(line => line.getBoundingClientRect()).filter(box => box.width > 0 && box.height > 0)
  if (page === undefined || lines.length === 0) return []
  // a long text is drawn beyond what the page shows of it: only the part in sight can be covered
  const box = { left: Math.max(page.left, Math.min(...lines.map(box => box.left))), top: Math.max(page.top, Math.min(...lines.map(box => box.top))), right: Math.min(page.right, Math.max(...lines.map(box => box.right))), bottom: Math.min(page.bottom, Math.max(...lines.map(box => box.bottom))) }
  return box.right > box.left && box.bottom > box.top ? [box] : []
}

type Props = {
  step: number
  seen: Seen
  /** What the open document is written in: the button for a heading has another name in LaTeX. */
  writing: Writing
  onStep(step: number): void
  onSettings(): void
  /** Gone through or ended: either way the first steps were seen. */
  onEnd(): void
}

export function FirstSteps({ step, seen, writing, onStep, onSettings, onEnd }: Props) {
  const t = m.firstSteps
  const now = STEPS[step] ?? STEPS[0]!
  const words = t.steps[now.id]
  const isLast = step >= STEPS.length - 1
  const lack = now.lacks?.(seen) ?? null
  const isTask = now.isDone !== undefined
  const isDone = now.isDone?.(seen) ?? false
  const title = useRef<HTMLHeadingElement>(null)
  const titleId = useId()

  // the part of the window this step is about is marked while the step is shown
  useEffect(() => {
    if (now.marks === '') return
    const marked = [...document.querySelectorAll(`[data-steps~="${now.marks}"]`)]
    marked.forEach(part => part.classList.add('pointed-at'))
    return () => marked.forEach(part => part.classList.remove('pointed-at'))
  }, [now.marks, seen.hasDocument, seen.tab])

  // the card lies over neither the buttons it speaks about, nor the two that open a document, nor, while the text is the task, the lines written so far
  const card = useRef<HTMLElement>(null)
  const [corner, setCorner] = useState<Corner>('left bottom')
  const keepsTextFree = now.marks === 'write' || now.marks === 'save'
  useLayoutEffect(() => {
    const place = () => {
      if (card.current === null) return
      const { width, height } = card.current.getBoundingClientRect()
      const buttons = [...document.querySelectorAll(`button[data-steps~="${now.marks}"], .welcome button[data-steps~="open"]`)].map(part => part.getBoundingClientRect()).filter(box => box.width > 0)
      setCorner(cornerFor({ width, height }, { width: window.innerWidth, height: window.innerHeight }, [...buttons, ...(keepsTextFree ? writtenLines() : [])]))
    }
    place()
    window.addEventListener('resize', place)
    return () => window.removeEventListener('resize', place)
  }, [step, now.marks, keepsTextFree, seen.hasDocument, seen.isReady, seen.words, isDone, lack])

  // a step is read from its title when the author comes to it; a tick that appears while they work takes the keyboard from nothing
  useEffect(() => title.current?.focus({ preventScroll: true }), [step])

  const text = now.id === 'write' && writing === 'latex' ? t.writeLatex : words.text
  return (
    <aside ref={card} className={`first-steps ${corner}`} role="dialog" aria-labelledby={titleId} onKeyDown={e => e.key === 'Escape' && (e.stopPropagation(), onEnd())}>
      <p className="head">
        <span className="count">{t.count(step + 1, STEPS.length)}</span>
        {!isLast && <button className="link" onClick={onEnd}>{step === 0 ? t.notNow : t.end}</button>}
      </p>
      <progress value={step + 1} max={STEPS.length} aria-hidden="true" />
      <h2 id={titleId} tabIndex={-1} ref={title}>{words.title}</h2>
      {/* each step's further text is closed when the author comes to the step */}
      {words.more === '' ? <p>{text}</p> : <More key={now.id} className="" guide={now.guide} more={words.more}>{text}</More>}
      {words.sent !== '' && <p className="stays sent">{words.sent}</p>}
      {now.id === 'write' && lack === null && !isDone && <p className="so-far">{t.words(seen.words, WORDS)}</p>}
      {lack !== null && !isDone && <p className="missing" role="note">{lack === 'document' ? t.needsDocument : lack === 'ai' ? t.needsAi : t.needsAnswer}</p>}
      {(now.id === 'ai' || lack === 'ai') && !seen.isReady && (
        <p>
          <button onClick={onSettings}>{t.setUp}</button>
        </p>
      )}
      {isDone && <p className="ticked"><Confirmed stays>{words.done}</Confirmed></p>}
      <div className="steps">
        <span className="spacer" />
        {step > 0 && <button onClick={() => onStep(step - 1)}>{t.back}</button>}
        {isLast ? (
          <button className="primary" onClick={onEnd}>{t.done}</button>
        ) : isTask && !isDone ? (
          <button onClick={() => onStep(step + 1)}>{t.skipStep}</button>
        ) : (
          <button className="primary" onClick={() => onStep(step + 1)}>{step === 0 ? t.start : t.next}</button>
        )}
      </div>
    </aside>
  )
}
