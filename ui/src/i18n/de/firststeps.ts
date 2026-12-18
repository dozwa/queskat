// Die ersten Schritte: eine Karte je Schritt, in der Reihenfolge, die ein Text durch den Editor nimmt.
// Was zu tun ist, steht in `text`, in ein, zwei Sätzen; was man einmal wissen sollte, in `more`;
// `done` sagt die Karte, sobald der Editor den Schritt getan sieht. Die Namen von Schaltflächen und
// Reitern kommen von dort, wo das Fenster sie hat, damit die Karte keinen anders nennt.
import { app } from './app'
import { dialogs } from './dialogs'
import { formatbar } from './formatbar'
import { panels } from './panels'
import { settings } from './settings'

export const firstSteps = {
  label: 'Erste Schritte',
  count: (now: number, of: number) => `Schritt ${now} von ${of}`,
  start: 'Beginnen',
  notNow: 'Jetzt nicht',
  back: 'Zurück',
  next: 'Weiter',
  skipStep: 'Schritt überspringen',
  done: 'Fertig',
  end: 'Erste Schritte beenden',
  needsDocument: 'Für diesen Schritt muss ein Dokument geöffnet sein.',
  needsAi: 'Für diesen Schritt braucht es die KI. Richten Sie sie ein, oder überspringen Sie den Schritt.',
  needsAnswer: 'Es gibt noch keine Antwort: Fragen Sie zuerst, im Schritt davor, oder überspringen Sie diesen.',
  setUp: 'KI einrichten…',
  words: (now: number, of: number) => `${now} von ${of} Wörtern`,
  /** Der Schritt Schreiben in einem LaTeX-Dokument, dessen Schaltfläche für eine Überschrift anders heißt. */
  writeLatex: `Schreiben Sie vier, fünf Sätze über etwas, das Sie gut kennen: etwa woran Sie gerade arbeiten. Beginnen Sie mit einer Überschrift: Die Schaltfläche „${formatbar.latex.title.name}“ über dem Text schreibt sie.`,
  steps: {
    welcome: {
      title: 'Ihr erster Text mit QuesKat',
      text: 'In etwa zehn Minuten schreiben Sie einen kurzen Text, verbinden die KI, die Sie gern nutzen, fragen sie zu Ihrem Text und haben am Ende die Erklärung Ihrer KI-Nutzung. Die KI gibt Rückmeldung und schreibt nie für Sie.',
      more: `Jeder Schritt nennt eine Sache, die im Fenster zu tun ist, und wird abgehakt, sobald der Editor sie getan sieht. Sie können einen Schritt überspringen, zurückgehen oder jederzeit beenden. Die ersten Schritte finden Sie in den Einstellungen unter „${settings.sections.about.name}“ jederzeit wieder.`,
      sent: '',
      done: '',
    },
    document: {
      title: 'Ein Dokument beginnen',
      text: `Klicken Sie auf „${app.new}“, lassen Sie „${dialogs.newKinds.markdown}“ gewählt, geben Sie Ihrem Text einen Titel und wählen Sie, wo er liegen soll.`,
      more: `Ein Dokument ist eine Datei, irgendwo auf Ihrem Computer. Sein KI-Protokoll, seine Experten und sein Plan gehören zu dieser Datei und liegen in einem versteckten Ordner daneben. Einen Text, den Sie schon haben, öffnen Sie mit „${app.open}“; die ersten Schritte gehen darin genauso weiter.`,
      sent: '',
      done: 'Ein Dokument ist geöffnet.',
    },
    write: {
      title: 'Schreiben',
      text: `Schreiben Sie vier, fünf Sätze über etwas, das Sie gut kennen: etwa woran Sie gerade arbeiten. Beginnen Sie mit einer Überschrift: Die Schaltfläche „${formatbar.formats.heading.name}“ über dem Text schreibt ihr Zeichen.`,
      more: 'Die Zeichen sind Markdown: reiner Text, den jedes Programm lesen kann und der hier beim Tippen gestaltet wird. Die anderen Schaltflächen schreiben Fettdruck, Listen, Links und Zitate auf dieselbe Weise. Diesen Text können nur Sie ändern; die KI hat keinen Weg dazu.',
      sent: '',
      done: 'Eine Überschrift und genug Wörter, um danach zu fragen.',
    },
    save: {
      title: 'Speichern',
      text: `Klicken Sie auf „${app.save}“, oder drücken Sie die Tasten dafür.`,
      more: `Neben dem Namen des Dokuments sagt die Leiste, ob es gespeichert ist. Von selbst speichert der Editor nur, wenn Sie das wollen: Einstellungen, unter „${settings.sections.files.name}“.`,
      sent: '',
      done: 'Nichts ist ungespeichert.',
    },
    ai: {
      title: 'Ihre KI verbinden',
      text: 'Klicken Sie auf „KI einrichten…“, wählen Sie, woher die Antworten kommen, testen Sie die Verbindung und speichern Sie.',
      more: 'Es gibt vier Wege: Claude, mit einem Schlüssel von Anthropic; ein Modell auf Ihrem eigenen Computer über Ollama oder LM Studio, bei dem nichts den Computer verlässt; Claude Code, mit der Anmeldung, die es schon hat; oder ein anderer Anbieter wie OpenAI, Google Gemini, Mistral oder OpenRouter, mit einem Schlüssel dieses Anbieters. Die Einrichtung sagt bei jedem, was an wen gesendet wird. Ein Schlüssel liegt im Schlüsselspeicher Ihres Systems, nicht in einer Datei.',
      sent: '',
      done: 'Die KI ist eingerichtet.',
    },
    ask: {
      title: 'Zum Text fragen',
      text: `Klicken Sie im Reiter „${app.tabAsk}“ auf „${panels.feedback}“, eine der vorbereiteten Anfragen.`,
      more: 'Die Antwort erscheint neben Ihrem Text: ein Urteil und einzelne Punkte. Sie können auch in eigenen Worten fragen, im Feld darunter. Bitten Sie die KI, für Sie zu schreiben, lehnt sie ab oder kennzeichnet, was sie geschrieben hat, als KI-Text für Ihre Offenlegung.',
      sent: 'Ihre Frage und Ihr Text gehen an die KI, die Sie eingerichtet haben.',
      done: 'Die KI hat geantwortet.',
    },
    said: {
      title: 'Sagen, was daraus wurde',
      text: 'Lesen Sie die Antwort. Überzeugt Sie ein Punkt, ändern Sie Ihren Text selbst. Geben Sie dann mit den Schaltflächen unter dem Punkt an, was aus ihm wurde.',
      more: 'Das macht das Protokoll ehrlich: Es hält fest, was die KI gesagt hat, und auch, was Sie damit gemacht haben. Unter einer Antwort, die keine Liste von Punkten ist, steht dieselbe Wahl.',
      sent: '',
      done: 'Sie haben angegeben, was daraus wurde.',
    },
    log: {
      title: 'Das Protokoll ansehen',
      text: `Öffnen Sie den Reiter „${app.tabLog}“.`,
      more: 'Dort steht jede Frage und jede Antwort, mit dem, was Sie damit gemacht haben. Text aus einer Antwort, der in Ihrem Dokument auftaucht, wird ebenfalls vermerkt. KI-Nutzung außerhalb des Editors, etwa in einem anderen Chat, können Sie dort von Hand angeben.',
      sent: '',
      done: 'Das Protokoll ist geöffnet.',
    },
    disclosure: {
      title: 'Die Offenlegung schreiben',
      text: `Klicken Sie auf „${app.disclosure}“, lesen Sie die Erklärung und schließen Sie sie wieder.`,
      more: `Die Offenlegung ist die Erklärung Ihrer KI-Nutzung, aus dem Protokoll erstellt. Prüfen Sie sie und passen Sie sie an die Regeln Ihrer Einrichtung an; „${dialogs.writeDisclosure}“ legt sie als Dateien neben Ihr Dokument.`,
      sent: '',
      done: 'Sie haben Ihre Offenlegung gesehen.',
    },
    experts: {
      title: 'Experten',
      text: 'Experten sind Gutachter mit einem eigenen Blickwinkel, etwa ein strenger zweiter Gutachter. Wählen Sie, wer zu Ihrer Gruppe gehört, geben Sie ihnen mit, was sie über Ihre Arbeit wissen sollen, und verknüpfen Sie Dateien wie Wortlisten oder Methodendefinitionen als ihr Hintergrundwissen.',
      more: '',
      sent: '',
      done: '',
    },
    live: {
      title: 'Live-Review',
      text: `Sobald Sie es einschalten, lesen die gewählten Experten beim Schreiben mit und geben kurze Hinweise, wenn Sie innehalten. Wie oft sie sich melden, steht in den Einstellungen. Der Reiter steht anfangs nicht in der Reihe: Die Einstellungen fügen ihn unter „${settings.sections.look.name}“ hinzu.`,
      more: '',
      sent: '',
      done: '',
    },
    plan: {
      title: 'Plan',
      text: `Halten Sie fest, was der Text abdecken muss. Der Editor zeigt, wie weit Sie sind, und kann Ihre Punkte am Text prüfen. Auch dieser Reiter wird in den Einstellungen unter „${settings.sections.look.name}“ hinzugefügt.`,
      more: '',
      sent: '',
      done: '',
    },
    sources: {
      title: 'Quellen',
      text: 'Durchsuchen Sie Ihre Zotero-Bibliothek und zitieren Sie daraus, fügen Sie Literaturdateien hinzu und prüfen Sie, ob sich die Literaturangaben in Ihrem Text finden lassen.',
      more: '',
      sent: '',
      done: '',
    },
    export: {
      title: 'Exportieren',
      text: `„${app.export}“ schreibt eine PDF- oder Word-Datei Ihres Textes, mit seinen Literaturangaben.`,
      more: '',
      sent: '',
      done: '',
    },
    around: {
      title: 'Am Rand',
      text: `In den Einstellungen stehen Aussehen, Sprachen und Tastenkürzel. „${app.calm}“ in der Fußzeile blendet die Erklärungen aus. Wenn etwas schiefgeht, meldet die rote Schaltfläche einen Fehler. Die ersten Schritte finden Sie in den Einstellungen unter „${settings.sections.about.name}“ jederzeit wieder.`,
      more: '',
      sent: '',
      done: '',
    },
  },
}
