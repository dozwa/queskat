# The window's rules: which form a thing takes

Every part of the window takes one of the forms below, chosen by this rule and not anew each time,
so that an author who has learnt one dialog, one message and one explanation knows them all.

A change to the interface is checked against this file before it is committed. A change that needs
a form the rule does not allow changes the rule here first, in the same commit, with the reason.

## Three questions for a case in doubt

1. **Must the author know it to act rightly?** Then it is shown where they act: not in a tooltip,
   not behind "More", not hidden by the calm mode.
2. **Is it used while writing, with the text in view?** Then it is inline in the side panel.
3. **Is it a task with a beginning and an end that needs room?** Then it is a dialog.

## The forms

| Form | Used when | Not for |
|---|---|---|
| **Inline in the side panel** | The thing is used while writing, again and again, with the text in view: asking, hints, classifying, the list of sources. Two fields at most. | Setting something up; anything with more than two fields; a list that pushes what the tab is for out of sight. |
| **Dialog over the window** | A task with a beginning and an end that needs room or several fields, done now and then: settings, export, managing files, making the plan. Also a question that must be answered before a part of the editor may work, with Esc and a button that leave it unanswered: what happens to the editor's own files in a repository, whether a repository is trusted (#133). | Things looked at while writing; a mere message. |
| **Small panel at its place** | Detail about one thing on the screen, looked at and closed: the figures behind a count, the choices of one entry. | Anything that must not be missed; anything that is saved. |
| **Message** | The outcome of something the author started. | Explaining how something works. |
| **Sign of work** | Everything that takes longer than a second. | |
| **Label** | Always: a field or button says what it is by its own words. | |
| **Explanation, always shown** | What is sent to whom, what cannot be undone, what the author agrees to, and why something does not do what was asked. | How-to and background. |
| **Explanation, hidden in the calm mode** | What a newcomer needs once and a practised author does not. The calm mode hides these and nothing else; it stays as it is. | The cases of the row above. |
| **"More"** | The second level of an explanation: detail, reasons, exceptions; at its end, where there is one, the way to the page of the user guide. | Anything one must know to act; anything one agrees to. |
| **Tooltip** | The name of a button that shows only a sign, its keyboard shortcut, the full form of something cut short. | Instructions, warnings, anything that stands nowhere else. |
| **Card of the first steps** | Leading a newcomer through the window once, by doing: one task at a time, beside the window and not over it, so that what it speaks about can be tried at once. | Anything needed in daily use; a message; a question that must be answered. There is one such card, and no second guide of this kind. |
| **Hint on form at the field** | The form an entry must have (a date, a number): an example in or under the field, and the mark of a wrong entry at that field. | A paragraph that describes a format to type by hand. |

## How each form behaves

- **Dialog.** Laid over the window, which is dimmed and cannot be used meanwhile. A heading that
  names the task. The emphasised button does it and is named after what it does ("Export", "Save
  plan"); "Cancel" beside it leaves everything as it was. A dialog that
  manages a list in which every change holds at once (linking a file, unlinking it) has one
  button instead, "Done". Esc is "Cancel". The keyboard's focus
  goes into the dialog when it opens, stays in it, and returns to where it came from.
- **Small panel at its place.** Opens by a click on the thing it belongs to and closes by a click
  elsewhere or Esc. No "Save": it shows, or what is chosen in it holds at once.
  One small panel opens by what is typed and not by a click: the proposals of citation keys at the
  cursor, after the `@` of a citation or inside `\cite{…}` (#99). A click would take the hands off
  the text in the middle of a sentence. It opens nowhere else, the arrow keys move in it, Enter
  takes the marked proposal, and Esc or typing on closes it; whatever it offers is also reached
  without it, by the search in the Sources tab.
- **Message.** What worked and needs nothing more is a short confirmation that goes by itself
  ("Copied."); one that also says something to read (where a file went) stays.
  What worked and has a next step stays, with that step as a button and "Close" (an export: "Show
  in Finder"). "Close" ends the task with it, unless the dialog behind the
  message still holds something to read (the text of a disclosure): then it closes the message alone. An error always stays, is marked as an error, and says what happened and what to do.
  What waits for the author to choose before the editor can go on (the document's file was
  changed outside the editor while the window holds unsaved changes) is a band like an error's,
  in red, that stays until they have chosen, with the choices as links in it.
  A success and an error never look alike.
- **Sign of work.** A moving mark, not a greyed button alone: grey says "cannot be used". Where
  there is a count, it is shown and rises ("112 of 378"). What runs longer than ten seconds can be
  stopped, and what it found up to then is kept.
- **Explanation.** An explanation of the kind that is always shown is marked as such (`stays`), and
  the calm mode leaves it. A button that cannot be used has its reason in words beside it, not in
  its tooltip; where a click can say the reason itself ("Explain" with nothing typed), the button
  stays usable and says it. One sentence, two at most. What goes beyond is behind "More" (`ui/src/more.tsx`),
  the one way to show further information on request, and closed whenever it is drawn. There is
  no third level in the window: where there is more to say, the opened text ends with a link to
  its page of the user guide (the repository's wiki), which opens in the browser.
- **Card of the first steps.** It lies in a corner and the window stays usable; a dialog would lock
  what the author is to try. It names one thing to do, in a sentence or two, with the rest behind
  "More" and from there the page of the user guide. Once the editor sees the thing done, the card
  says so with the tick of a message that stays; the tick is read from what is there (the
  document, the log, the set-up), so first steps begun again know what is done. It never holds
  the author: a step that is not done has "Skip this step" in place of the emphasised "Next", a
  step that cannot be done says what it lacks, and the whole can be ended at every step. What a
  step sends to whom is said in the card before the author acts, as an explanation that is
  always shown. The part of the window a step is about is marked with the highlighter's line.
  The card keeps off the buttons it speaks about and, while the text is the task, off the lines
  being written. It is away while a dialog is open. It takes the keyboard's focus when the
  author moves to a step or comes back from a dialog, and never when a tick appears, so that it
  takes no key from someone who is typing. The calm mode does not hide it: it was asked for.
- **Tooltip.** A few words. Whatever it says is also reachable without a pointer.

## What each form looks like

The window is drawn in two inks (the head of `ui/src/styles.css` says it in full): what the author
writes and does is in ink, what comes from the AI in proof blue, and blue is used for nothing else.
Red is for what waits for the author or went wrong, green for what is done, highlighter yellow for
AI text in the document and for a note. The forms take their look from that, so that colour means
the same in every one of them:

- **The accent colour** (#85) is a fifth colour, the author's own choice in the settings, and it
  means nothing: it is drawn where ink is used for emphasis (the emphasised button, ticks, the
  line under the chosen tab, the frame around what the keyboard is on) and never in place of
  blue, red, green or yellow. An author asked for a colour of their own; a window that may be
  made one's own without losing what its colours say was the reason to allow it. The editor draws
  it darker or lighter where it would not stand apart from the page, and says so at the field.
- **Buttons.** One emphasised button in a dialog, filled with ink or with the accent colour: the one that does the task. The
  others are outlined. An action inside a line of text or a second way ("Edit as text", "Export
  once more") is a link, underlined. Chips, fully round, are for a choice among a few.
- **Dialog and small panel** are paper lifted off the desk: the page's colour, the larger radius,
  a shadow. A dialog's title is set in the serif of the text; a small panel has none.
- **Message.** The proofreader's tick in green, drawn once when it appears, beside a title that
  repeats the word of the button that did it ("Export" gives "Exported"). An error is a band in
  red wash where it happened.
- **Sign of work.** A thin line of ink that keeps being drawn while the author's own task runs,
  and grows to the share that is done once there is something to count. Where the AI is at work,
  it is the blue dot that pulses. Neither moves for someone who asked for less motion.
- **Type and shape.** The window's own type has one scale of five sizes (the word on a mark, a
  hint under a thing, what stands beside the main thing, controls and running text, the line a
  place opens with) and titles in the serif of the text; corners have three radii (a mark inside
  a line, a control or box, a dialog). Colours, sizes and radii are named values in one place,
  the head of `ui/src/styles.css`, for the light and the dark look; no rule below it writes a
  value of its own. A colour scheme (#40) is one more block of the same colours in that place,
  and what a colour means stays the same in every scheme; a test holds each to its contrast.
- **Fields.** The label above in the weight of a name; a hint on form small and grey under it; a
  wrong entry with a red edge and its reason in red under the field.

## The same thing, the same way

- One action looks and works alike wherever it appears: classifying an answer has the same buttons
  under an expert's review, at a hint of the live review and in the log.
- One thing has one name in every tab and in both languages of the interface.
- Where a setting cannot do what its box says, the window says so at the box.
- Each form is one component (`More` for the second level of an explanation; `Dialog`, `Popover`,
  `Done` and `Confirmed` for the two kinds of message, and `Working` in `ui/src/parts.tsx`; `FirstSteps` in `ui/src/firststeps.tsx` for the card of the first steps). A new place uses the component and builds no form
  of its own.

## What it rests on

No single standard decides these questions. The rule follows progressive disclosure (Nielsen Norman
Group: what most need most of the time is shown, the rest is one step away, never more than two
levels deep), the platform guidelines where they agree (Apple's Human Interface Guidelines,
Microsoft's Fluent, Google's Material Design), the WAI-ARIA Authoring Practices of the W3C for how a
dialog, a tooltip and a disclosure behave for keyboard and screen reader, WCAG 2.2 (1.4.13 content
on hover or focus, 3.3.2 labels or instructions), and the aims of ISO 9241-110:
self-descriptiveness, conformity with expectations, learnability.

## Where the window departs from the rule today

The departures found in the feedback on the dev build 0.2.0-dev (November 2026) are mended, and
the rest of the window was gone through with the check afterwards (#60): head of the window,
markdown bar, status bar, the tabs Ask, Project and Log, the dialogs Settings, Disclosure, Report
a bug, the first start with the terms, the messages of the update check. What that found is
mended too. A newly found departure is added here with its issue, and goes when the issue is done.

| Place | Departure | Issue |
|---|---|---|
| | None known. | |
