// The first steps: one card per step, in the order a text takes through the editor. A step with
// something to do says it in `text`, in a sentence or two; what is good to know once is in `more`;
// `done` is what the card says once the editor saw it done. Names of buttons and tabs are taken
// from where the window has them, so that the card never calls one by another name.
import { app } from './app'
import { dialogs } from './dialogs'
import { formatbar } from './formatbar'
import { panels } from './panels'
import { settings } from './settings'

export const firstSteps = {
  label: 'First steps',
  count: (now: number, of: number) => `Step ${now} of ${of}`,
  start: 'Start',
  notNow: 'Not now',
  back: 'Back',
  next: 'Next',
  skipStep: 'Skip this step',
  done: 'Done',
  end: 'End the first steps',
  needsDocument: 'This step needs an open document.',
  needsAi: 'This step needs the AI. Set it up, or skip the step.',
  needsAnswer: 'There is no answer yet: ask first, in the step before, or skip this one.',
  setUp: 'Set up the AI…',
  words: (now: number, of: number) => `${now} of ${of} words`,
  /** The step Write in a LaTeX document, whose button for a heading has another name. */
  writeLatex: `Write four or five sentences about something you know well: what you are working on at the moment, say. Begin with a heading: the button “${formatbar.latex.title.name}” above the text writes it.`,
  steps: {
    welcome: {
      title: 'Your first text with QuesKat',
      text: 'In about ten minutes you write a short text, connect the AI you like to use, ask it about your text, and end with the statement of your AI use. The AI gives feedback and never writes for you.',
      more: `Each step names one thing to do in the window and is ticked once the editor sees it done. You can skip a step, go back, or end at any time. The first steps are in Settings under ${settings.sections.about.name} whenever you want them again.`,
      sent: '',
      done: '',
    },
    document: {
      title: 'Begin a document',
      text: `Click “${app.new}”, leave “${dialogs.newKinds.markdown}” chosen, give your text a title, and choose where to keep it.`,
      more: `A document is one file, anywhere on your computer. Its AI log, experts and plan belong to that file and lie in a hidden folder beside it. A text you already have is opened with “${app.open}”, and the first steps go on in it just as well.`,
      sent: '',
      done: 'A document is open.',
    },
    write: {
      title: 'Write',
      text: `Write four or five sentences about something you know well: what you are working on at the moment, say. Begin with a heading: the button “${formatbar.formats.heading.name}” above the text writes its mark.`,
      more: 'The marks are markdown: plain text that any program can read, styled here while you type. The other buttons write bold, lists, links and citations in the same way. Only you can change this text; the AI has no way to.',
      sent: '',
      done: 'A heading and enough words to ask about.',
    },
    save: {
      title: 'Save',
      text: `Click “${app.save}”, or press its keys.`,
      more: `Beside the name of the document the bar says whether it is saved. The editor saves by itself only if you want that: Settings, under ${settings.sections.files.name}.`,
      sent: '',
      done: 'Nothing is unsaved.',
    },
    ai: {
      title: 'Connect your AI',
      text: 'Click “Set up the AI…”, choose where the answers come from, test the connection, and save.',
      more: 'There are four ways: Claude, with a key from Anthropic; a model on your own computer through Ollama or LM Studio, where nothing leaves the computer; Claude Code, with the sign-in it already has; or another provider such as OpenAI, Google Gemini, Mistral or OpenRouter, with a key from that provider. The set-up says for each what is sent to whom. A key is kept in your system’s key store, not in a file.',
      sent: '',
      done: 'The AI is set up.',
    },
    ask: {
      title: 'Ask about your text',
      text: `In the tab “${app.tabAsk}”, click “${panels.feedback}”, one of the ready-made requests.`,
      more: 'The answer appears beside your text: a verdict and single points. You can also ask in your own words, in the field below. If you ask the AI to write for you, it says no, or marks what it wrote as AI text for your disclosure.',
      sent: 'Your question and your text go to the AI you set up.',
      done: 'The AI has answered.',
    },
    said: {
      title: 'Say what became of it',
      text: 'Read the answer. If a point convinces you, change your text yourself. Then say what became of the point, with the buttons under it.',
      more: 'This is what makes the log honest: it holds what the AI said and also what you did with it. An answer that is no list of points has the same choice under it.',
      sent: '',
      done: 'You have said what became of it.',
    },
    log: {
      title: 'Look at the log',
      text: `Open the tab “${app.tabLog}”.`,
      more: 'Every question and answer is listed there, with what you did with it. Text from an answer that turns up in your document is noted as well. AI use outside the editor, in another chat for example, you can state there by hand.',
      sent: '',
      done: 'The log is open.',
    },
    disclosure: {
      title: 'Write the disclosure',
      text: `Click “${app.disclosure}”, read the statement, and close it again.`,
      more: `The disclosure is the statement of your AI use, built from the log. Check it and adapt it to your institution’s rules; “${dialogs.writeDisclosure}” puts it into files beside your document.`,
      sent: '',
      done: 'You have seen your disclosure.',
    },
    experts: {
      title: 'Experts',
      text: 'Experts are reviewers with a point of view, such as a strict second reviewer. Choose who is in your group, tell them what they should know about your work, and link files such as wording rules or method definitions as their background knowledge.',
      more: '',
      sent: '',
      done: '',
    },
    live: {
      title: 'Live review',
      text: `Once you turn it on, the experts you choose read along while you write and leave short hints when you pause. How often they speak up is set in Settings. The tab is not in the row at first: Settings, under ${settings.sections.look.name}, adds it.`,
      more: '',
      sent: '',
      done: '',
    },
    plan: {
      title: 'Plan',
      text: `Write down what the text has to cover. The editor shows how far you are, and can check your points against the text. This tab too is added in Settings, under ${settings.sections.look.name}.`,
      more: '',
      sent: '',
      done: '',
    },
    sources: {
      title: 'Sources',
      text: 'Search your Zotero library and cite from it, add bibliography files, and check whether the references in your text can be found.',
      more: '',
      sent: '',
      done: '',
    },
    export: {
      title: 'Export',
      text: `“${app.export}” writes a PDF or a Word file of your text, with its references.`,
      more: '',
      sent: '',
      done: '',
    },
    around: {
      title: 'Around the edges',
      text: `Settings holds the look, the languages and the shortcuts. “${app.calm}”, in the footer, hides the explanations. If something goes wrong, the red button reports a bug. These first steps are in Settings under ${settings.sections.about.name} whenever you want them again.`,
      more: '',
      sent: '',
      done: '',
    },
  },
}
