# Changelog

What changed, for people who use the editor. Two things are kept apart here:

- **On `dev`, in no release** is what the branch `dev` holds beyond the last release. Nobody has
  it unless they build the editor themselves.
- **Releases** are the installers on the [releases page](https://github.com/dozwa/queskat/releases).
  A change is in a release only when it stands under that release's heading. The branch `main` is
  the state of the last one.

When `dev` is merged into `main`, a release is made, and everything in the first section moves
to a new heading with its version and date; the release workflow does that (see `DEVELOPING.md`). Numbers like #7 are issues on GitHub.

## On `dev`, in no release

- - The notes on the branches say that `dev` holds the first steps and the named providers beyond alpha 0.3.4.
- First steps: the tour of twelve cards that only described the window is replaced by a lesson to do. The author begins a document, writes a short text of their own, saves it, connects their AI, asks for feedback, says what became of it, looks at the log and opens the disclosure; each step is ticked once the editor sees it done, and the last six show the parts not practised (experts, live review, plan, sources, export, the edges). Every step can be skipped, a step that needs a document or the AI says so, and the card says where the text goes before the one step that sends it. It begins by itself for a new author; whoever has seen the tour finds it on the start page and in Settings under About.
- Setting up the AI: under "Another provider" the names OpenAI, Google Gemini, Mistral and OpenRouter fill in that provider's address, so that it need not be looked up and typed. The key and the model are still the author's to give; "Test the connection" lists the models.
- For developers: the notes on the branches name alpha 0.3.4 and `0.3.5-dev`.

## Releases

### 0.3.4, alpha (2026-12-17)

- What you had typed and not saved is offered also when its document cannot be opened any more: the file is gone (a drive that is not connected, a folder that was moved), cannot be read, or was written in another encoding by another program. Until now the editor said only that it could not open the file, and nothing that the text was still there. You can save it as a file of its own; the document's file is left as it is.
- **Nothing is sent unencrypted through the internet.** An address with `http://` works for a server on this computer and, with a note at the field, in your own network (by its number, a name without a dot, or one that ends in `.local`, `.lan`, `.internal` or `.home.arpa`). Any other is refused: such a server needs `https://`.
- **An API key belongs to the address it was given for.** Until now a key was kept for the kind of provider, and went along when the address was changed, to a gateway or another server. The key you have stored is kept for the address you have set now; for any other address the settings ask for the key that belongs there, also where a document has an AI address of its own. `ANTHROPIC_API_KEY` from the environment is used for Anthropic's own address only. A server that sends a call on to another server no longer takes the key there.
- **git runs no program of a repository you do not trust.** A folder that someone sends you with its `.git` can name programs in its settings or bring hooks, and git ran them as soon as you opened the document in it. The editor now looks for them first, shows them and asks whether you trust the repository; until you say yes it runs no git there, and writing and saving go on as always. It asks once, and again only when other programs are named. A clone from a server names none, and Git LFS set up for your computer is not asked about. This needs git 2.26 (2020) or later.
- **The window no longer freezes during slow work**: opening a document from a network or cloud folder, reading a large export of chats, writing the disclosure, copying a picture, the steps of the Sync dialog and a question of the system's key store held the whole window still until they were done. They now run beside it, and the window says what it is waiting for. While another document is on its way, the old text takes nothing typed, so that no word is lost with it.
- **A pull, a push or a commit no longer waits without end**: a connection that ssh keeps open for later held the Sync dialog although the pull was done, and "Stop" ended git but not what git had started. A commit can now be stopped too (a hook or a signature can take long), and git is asked to end before it is killed, so that it leaves no lock behind that refuses the next commit. The same holds for building a PDF with LaTeX.
- The shortcuts rest under every dialog. Under some (the plan, a statement of AI use outside the editor, the dialogs about pictures and updates) they still worked: Cmd/Ctrl+O under the plan's dialog opened another document, and "Save plan" then wrote the old plan into it. An answer of the AI shows no pictures, so that none can be fetched from an address the AI names. And a check of the references ends when another document is opened, instead of going on with that document's references.
- On Windows, a character typed with AltGr (² and ³ on a German keyboard) is no longer taken for a shortcut with Ctrl and Alt, which swallowed the character and made the line a heading.
- An answer that is still coming in when you open another document is stopped in the document it was asked in, and logged there as far as it came. Until now it ran on: its text could appear under a question asked in the new document, and it could not be stopped any more.
- A LaTeX document whose file name begins with a hyphen is built as a file; its name was read by LaTeX as one of its options.
- A source from Zotero whose date is typed as "March 2020" or "15/03/2020" shows its year; until now the first four characters were taken ("Marc", "15/0").
- A `.gitignore` that is not written as UTF-8 is no longer replaced by the editor's own lines when it adds to it: it is left as it is, and the editor says why nothing was added.
- An answer through Claude Code that you stop no longer leaves its working folder behind in the system's temporary folder; it held the instructions for the AI with the text of your linked files.
- **A question to the AI no longer waits without end**: when the connection went away without saying so (a laptop that slept, a network that changed), asking, the live review, the check of the plan and "Test connection" kept showing that they were at work, and only asking could be stopped. A call now gives up after five minutes without a sign from the provider (30 seconds for the connection) and says "The AI did not answer in time."
- The technical log leaves out the whole of a path that has spaces in it; until now the words between its pieces (names of folders and files) could reach the log. Text in plain quotation marks and in »…« is left out as well.
- Going back to a saved state no longer writes over a file that was changed outside the editor (by a sync or a pull) without a word: it is refused, and the window asks first which text stays, as it does at a save.
- When a program of the AI's changes the log during an answer, the log is set back as before, but the question that was just asked now stays on the record; until now it was lost with the change, and the answer then stood in the log without it and in no disclosure.
- The check of the plan's points counts a point once, however often the AI names it in its answer; a point named twice could turn the count of missing points into a number without sense.
- A ChatGPT export that was cut short or edited (a message that is named and missing, a time that is none) is read as far as it goes.
- The hints on a LaTeX document no longer fail on `\verb` whose mark is a character like `§`.
- **A log file that was cut inside a letter no longer locks the log**: if the editor stopped while it wrote a line of the AI log, and the line ended inside a letter like "ü", the whole log could not be read: no question could be asked and no disclosure made until the file was repaired by hand. The cut line is now skipped like any other torn line.
- **A save that is stopped halfway costs no text**: the document is written in place, so a crash, a power cut or a full disk in that moment left it empty or cut short. The text is now kept aside whole before the file is touched, and offered when the document is opened next, like other unsaved text. The editor's own files (settings, a project's files) are written beside the old file and put in its place in one step, so that a file cut short no longer resets them.
- **Moving a document onto itself no longer deletes it**: "Move…" to the same file in another spelling (`thesis.md` to `Thesis.md` on a Mac or on Windows, or the same folder reached by a link) wrote the file and then removed it. It is now refused with "That is where the document already is."
- **A save marks as saved only what it saved**: what you typed while the file was being written counted as saved, so the window did not ask before closing and the characters could be lost. They now stay marked as unsaved and are saved after the next pause. And saving by itself no longer runs while another document is on its way into the window: in a narrow moment it could write the text of the document you left into the file you opened.
- **Undo no longer reaches into the document that was open before**: after opening a document, Cmd/Ctrl+Z brought back the text of the one before it (or an empty window), and a save then wrote that into the new file. Every document now starts with nothing to undo. Opening a document also no longer counts as a change: with saving by itself switched on, a file was written again each time it was opened, and a copy of unsaved text offered after a crash was dropped before you had chosen. A picture shown in the text is fetched anew for each document.
- **The AI's notes cannot be led out of their folder by a backslash**: on macOS and Linux a note whose name held backslashes and `..` passed as a note and reached the document or the log. A note's name is now one file name, and anything else is refused and logged as a refused write.
- **The disclosure says which part of the text an exchange was about** (#96): the register lists every exchange one by one, with its date, the model, what was asked, the part of the text and what you did with the answer, as universities ask for it. The part is named where the log holds it: the sections or lines a review was asked of, the lines of a live review, the line a passage of AI text was found at, and in a project the file. A question you typed names none, and the editor does not guess. The column "Chapters" of the table of purposes is now "Part of the text". Logs written before hold all of it too.
- **A short form of the disclosure for a journal** (#96): in the dialog "Disclosure", "Form" chooses between the register with its tables and a statement of a few sentences from the same log, written to a file of its own (`thesis.ai-statement.en.md`).
- **AI use outside the editor stands in the same overview** (#96, #65): each statement is a row in the table of purposes, and the exchanges of a kept chat are listed one by one beside the editor's own, with what you did with the chat. Until now they stood in a section of their own only.
- For developers: a landing page in `site/`, in German and English, built by `python3 site/build.py` with the released version and its downloads; `site/server/` serves it from a container without rights, without a port on the server and in a closed network of its own. A published release brings its version and downloads onto the page by itself. The app is unchanged.
- For developers: the notes on the branches name alpha 0.3.3 and `0.3.4-dev`.

### 0.3.3, alpha (2026-12-13)

##### Changed

- **In an export of a whole project every file begins on a new page,** in a PDF set by Typst or LaTeX and in a Word file: a chapter of a thesis or a book does. Until now the chapters ran on in one piece (#66).
- **The list of references has a heading in an export:** "References", or "Literaturverzeichnis" for a German manuscript, not numbered; in an export of a whole project it begins on a new page. Until now the list stood right under the last paragraph. Nothing is added where you have seen to it yourself: a text that ends with a heading (that one is the list's), one that places the list with `::: {#refs}`, and one whose front matter sets `reference-section-title` or `suppress-bibliography` (#66).

- **The notes for developers name the alpha 0.3.2** as where `main` stands.

##### Fixed

- **The export dialog says where the title of a whole project comes from.** It still named the first file's front matter; since 0.3.1 that is the title page in the Project tab, and the first file only while there is none (#66).

### 0.3.2, alpha (2026-12-13)

##### Added

- **Text typed since the last save survives a crash.** While a document has unsaved changes, the editor keeps its text aside every five seconds, on your computer only and not beside the document. When the editor or the computer stopped without asking (a crash, a power cut, a forced quit) and the document is opened again, a band says so: "Compare…" shows what the unsaved text would bring back, "Take it back" puts it into the window, unsaved as it was, and "Drop it" removes it. A save, or closing without saving when asked, leaves no copy. It also holds when the window alone stops and is loaded again while the editor goes on (#97).
- **An outline to click.** "Outline" at the top of the window (Cmd or Ctrl with Shift and O) lists the headings of the document by their levels, markdown and LaTeX alike, and marks the section the cursor is in; a click on a heading goes there. The shortcut can be changed in the settings like the others (#98).
- **Citation keys are proposed while you type one.** After the `@` of a citation in markdown (`[@…`) and inside `\cite{…}` and its relatives in LaTeX, a list at the cursor shows the keys of your sources that fit what is typed, each with its authors, year and title; the arrow keys choose, Enter writes the key, Esc closes the list. The document's own bibliography files come first, then Zotero on your computer where it runs with Better BibTeX; keys that begin with what you typed stand before those found by an author or a word of the title. An entry Zotero finds only by its abstract, a note or letters in the middle of a word is left out. Under the last line in view the list opens upward instead of lying over the bar at the window's lower edge. Nothing is proposed outside a citation, and nothing leaves your computer for it (#99).

##### Changed

- **The README, the roadmap and the notes for developers say what is true since 0.3.1.** The README's "What changed" ended at 0.2.1 and said nothing of usage figures; the roadmap listed finished epics and LaTeX support as open; `RELEASING.md` still said the release workflow had never run and signing was untried, and that the terms were drafts; `DEVELOPING.md` described the branches as of November and did not name the maker's server.
- **What "alpha", "beta" and "1.0" mean is written down,** in `docs/MATURITY.md`: what each stage promises, and what has to be true before the next one begins. The beta, 0.9.0, is aimed at for April 2027 and 1.0 for October 2027; the roadmap points there.
- **The roadmap names the functions still to come before the beta:** the part of the text in the disclosure (#96), text that survives a crash (#97), an outline (#98) and citation keys proposed while typing (#99). The second brain and glossaries come after the beta begins.

### 0.3.1, alpha (2026-12-11)

##### Added

- **A third, separate consent: which functions of the editor are used.** With it the editor counts, while it is open, how often each of a fixed list of its own functions was used (the markdown and LaTeX buttons, the switches of the view such as "Calm", the tabs and dialogs shown, and commands such as saving, exporting or asking), and sends the counts to its maker when it closes. Nothing that is not on the list is counted, and no text, file name or time is part of it; "Show what would be sent" shows the message. The question now says why it is asked (the editor is free, and what is used much is what gets developed further) and that the maker cannot tell whose figures they are. Who answered the question before is asked once more, with their earlier answers as they gave them and the new part unticked; the privacy statement has the third part (#94).

### 0.3.0, alpha (2026-12-11)

##### Changed

- **Usage figures are sealed for the key of the server that now runs.** The key pair was made on that server, and its private half has never been anywhere else (#63).
- **The editor asks at its first start for agreement to the terms of use, and separately whether it may send usage figures.** The terms and the privacy statement are complete and in force as of 2026-12-11: they name the provider, the server (Hetzner in Germany, behind Cloudflare's network), what Cloudflare sees of a message, the storage period of 365 days and the 14 days more that encrypted backups hold the figures. The agreement is a tick the author sets ("I have read … and I agree to the terms of use"), and only then does "Agree and go on" work; the two buttons stand on one line. The question about the figures follows the agreement at once, before the tour and before the AI is set up. Nothing is ticked in advance, a no changes nothing in what the editor can do, and without consent nothing is sent (#63, #14, #15).

### 0.2.6, alpha (2026-12-11)

#### Added

- **"New…" asks what to begin: a markdown or LaTeX document, or a markdown or LaTeX project.** A dialog takes the title and the authors, and for a project the names of its chapters; for LaTeX also how it cites (not yet, BibTeX with natbib, biblatex with Biber) and, for a project, whether it is an article, a report or a book. A LaTeX project is a folder of its own with `main.tex`, one file per chapter in `chapters/` and `references.bib`, and its PDF builds as it is made; a markdown project is a folder with its chapters and the project's file. A file or a folder that holds something is never written over (#87).
- **"How LaTeX works" beside the LaTeX buttons,** as markdown has it: what LaTeX is, the commands worth knowing (the frame of the file, title, headings, lists, pictures, tables, labels and references, citations, footnotes, formulas, the signs LaTeX reads as its own, comments), and the way to two guides in the browser (learnlatex.org, Overleaf's "Learn LaTeX in 30 minutes") (#91).
- **The LaTeX buttons write a quotation (`quote`) and a table (`tabular` with caption and label),** both of which LaTeX sets without a further package. A link stays out: it needs one (#91).
- **The first LaTeX document looks for LaTeX on the computer.** Where none is found, or the one found does not start, a dialog says so at once and not only when the PDF is built: it names the LaTeX that is usual on the system with the way to its page (MacTeX, MiKTeX, TeX Live; Tectonic as the small one), and "Check again" looks once more. The editor downloads and installs nothing. The dialog opens by itself once; afterwards it is reached from "Build PDF" ("LaTeX on this computer…") (#89).
- **A LaTeX the editor does not find can be linked:** "Choose folder…" in that dialog takes the folder that holds `pdflatex`, or the folder of the whole installation, and keeps it with the settings. A folder without a LaTeX is refused at the field (#89).
- **Hints on a LaTeX text, before LaTeX is run:** a brace or an environment that does not match, a `\ref` to a label the document does not have, a label given twice, a citation whose key is in no bibliography file, and a file or picture the text takes in that is not there. They are read against the whole document with the files it takes in, underlined in the text and listed in the status bar with their lines, as the export hints of a markdown document are; "LaTeX hints" in the status bar switches the underlines (#90).
- **ChkTeX's remarks among those hints,** where ChkTeX is installed with your LaTeX: its warnings on style and typography, in English, each named as ChkTeX's. "Text and look" in the settings switches them off; ChkTeX's own settings file is respected (#90).

#### Changed

- **A new LaTeX document begins with more than its class:** the language you write in (babel), title and authors where you gave them, and a first section. Until now a `.tex` file could only be made by typing that ending into the save dialog (#87).
- **The button on the start page is called "New…"** like the one at the top of the window, since both open the same dialog.
- **The three heading buttons of a LaTeX document are its three levels,** as in markdown: section, subsection, subsubsection, with the shortcuts of markdown's title, heading and subheading. Until now there were two, and the second button and shortcut wrote `\section` (#91).
- **LaTeX is looked for in more places:** every year's folder of a TeX Live (until now only 2025 and 2026, and only on Windows), TinyTeX in the user's folder, and MiKTeX installed for all users (#89).

#### Fixed

- **A LaTeX document that names its file of sources and cites nothing yet builds.** Where the editor runs LaTeX itself (no latexmk on the computer), BibTeX's "I found no \citation commands" stopped the build with "bibtex could not read the references"; with latexmk it built.

### 0.2.5, alpha (2026-12-11)

#### Added

- **How many hints one live review may bring** can be set (Settings ▸ Live review, 1 to 10, for every document or for one alone). The AI is told the number as a ceiling and to choose the hints that matter most. With nothing set it is asked for three at most, as before (#80).

#### Changed

- **A live review shows every hint the AI sent.** Until now the editor kept the first three and dropped the rest unseen; the number is now a request to the AI, and what it sends beyond it is shown and logged all the same (#80).
- **`DEVELOPING.md` says where a document's data lives** (the `.queskat` folder, a project's settings, a project of several files, the keys) and how a report of the Rust side is made so that the window can say it in two languages.
- **`DEVELOPING.md` says that the wiki describes the released state only:** a change on `dev` gets a note on its issue naming the pages that are due, and they are written when its alpha is made. It said before that the wiki is written with every change and marked.

### 0.2.4, alpha (2026-12-10)

#### Added

- **The AI may read a project's other files for one question.** Where that is switched off for
  the project (the Project tab), a check box under the question field allows it for the question
  being asked, and for that one only; what the AI reads goes to the AI provider, and the log says
  of that question that the other files could be read. (#26, #66)
- **A project of several files has a title page of its own.** In the Project tab, "Title, authors
  and abstract…" takes the title, a subtitle, the authors, a date and an abstract once for the
  whole project; they are kept in the project's file beside the order of its chapters. An export
  of the whole project has them as its front matter, and the front matter of the single files is
  left out there (it holds when a file is exported alone). Before, the first file's front matter
  stood for the whole book. A project without a title page is exported as before. (#26, #66)
- **An accent colour of your own.** In Settings under "Text and look", below the colour schemes:
  any colour, chosen with the system's colour field. It colours what is drawn in ink for emphasis
  (the main button of a dialog, ticks, the line under the chosen tab, the frame around what the
  keyboard is on) and holds for the light and the dark mode and every scheme. Blue, red, green
  and yellow keep what they stand for. Where the colour would not stand apart from the page, the
  editor draws it darker or lighter and says so at the field; the text on it is always one that
  can be read. A link takes it back to the scheme's own colour. (#85)
- **Colour schemes to choose from, one for light and one for dark.** In Settings under "Text and
  look", below "Light or dark": seven for each mode, with a small preview beside the choice. For
  light: Standard, Chalk, Mist, Sepia, Sand; for dark: Standard, Slate, Midnight, Olive, Lagoon;
  and in each mode one for colour blindness (what waits or went wrong is orange and what is done
  blue-green, so nothing is told apart by red against green) and one of high contrast (every text
  at 7:1 or more, lines drawn strong). With "As the system" the editor wears the light one by day
  and the dark one by night. Today's colours are the standard; nothing changes for anyone who
  chooses nothing. Every scheme's text reaches the contrast of WCAG AA, and a test holds it
  there. The system's own setting for more contrast does not choose a scheme by itself. (#40)
- The logo as vector graphics: illustration, sign, lettering, the logos and the app icons are in
  `branding/svg/` as SVG, for print and large sizes.

#### Changed

- **The README names projects of several files and the German reports** in its list of what the editor does.
- **A document moved to another folder without its log is offered the log it left behind.** Moved
  in the file manager without its `.queskat` folder, a document lost its AI log and its project's
  settings: the editor took it for a new file. The editor now keeps a list of the folders it has
  kept a log in (on this computer, in its own settings folder). A document without a log that
  has the name, or exactly the text, of a log left without its document in one of them is asked
  whether it is that document, moved; with a yes, the log and the settings come along. As with a
  renamed document, nothing is taken over unasked. (#26, #66)
- **A copy of a project is a project of its own.** A project's folder that is duplicated, as a
  start for the next book, shared its experts, linked files, sources and AI settings with the
  original, and a change in one changed the other. The editor now tells the copy apart when it is
  first opened, gives it the settings as they were, and says so. Nothing is written into the
  project's file for it. A project that is moved keeps its settings as before. (#26, #66)
- **What the app itself reports is said in German in a German window.** An error about a file,
  a provider, the export, git, a project or an update was an English sentence made on the Rust
  side, and a German window showed it as it came: an author met English exactly when something
  went wrong. Some 270 reports now reach the window with a name and their values, and the window
  says them in its language. What a program or a provider said itself (LaTeX's error, pandoc's
  last line, the provider's own words) is passed on as it came. Still English: the menu at the top
  of the screen, the reason a bibliography file or a reference style cannot be used in the
  Sources tab, and the reason an answer was cut off, which is part of the answer in the log. (#67)
- `DEVELOPING.md` lists what a further language would need, without adding one. (#67)
- `ROADMAP.md`: thesauri and glossaries as context (#82) have the week after the second brain,
  25 to 31 January 2027, because they build on what that week decides.
- `BACKLOG.md` no longer says that the workflow `Updates` never ran: it has, and what is left of
  the updates is a recorded update between two releases on each of the three systems (#62).
- The bridge for trying the window in a browser (`suites/src/bin/bridge.rs`) keeps what a project
  sets for itself. Before, "Save" in the settings failed there whenever a document was open, so
  no setting could be saved in the browser at all. For developers; the app is unchanged.

### 0.2.3, alpha (2026-12-06)

###### Added

- **Commit, pull and push from the editor**, for a document that lies in a git repository,
  markdown or LaTeX, with any server (GitHub, GitLab, your own) or none. "Sync…" in the head of
  the window lists what differs from the last commit: the document and what it names are ticked,
  other files and disclosure files are not, build files of LaTeX and the PDF built from a `.tex`
  are never offered. A commit takes
  the ticked files and nothing else; what was staged outside the editor stays as it is. A pull
  takes what the server has where that only moves the branch forward, and the document is loaded
  again; where both sides have commits the editor says so and changes nothing until the author
  merges them (the next entry). A push is never forced. The editor uses the git installed on the computer, with the
  sign-in and identity git has there, and keeps neither passwords nor tokens. (#2)

- **Commits of both sides are merged in the editor, and conflicts are solved there.** Where the
  author and the server both have commits, "Merge" in the Sync dialog puts them together. Where
  both changed the same lines, the merge waits: the dialog shows each such place with both
  versions and takes mine, theirs or both; a file that is no text, or that one side deleted, is
  taken whole from one side. Until the merge is finished it can be stopped, and everything is as
  it was before. Nothing is stashed, rebased or forced. (#2)

- **What happens to the editor's own files in a repository is the author's decision.** When a
  document in a repository is opened for the first time, the editor asks: leave `.queskat/` out on
  this computer only, leave it out for everyone through `.gitignore`, or commit it along. Each
  answer says what reaches the server and everyone with access to it. (#2)

- **Build files of LaTeX that a repository versions can be taken out of the versioning**, in a
  commit of its own; the files stay on the computer. (#2)

- **When the AI was asked about a document since its last commit, the commit's message says so.**
  The line is shown in the dialog before the commit is made. (#2)

- **LaTeX documents.** A file that ends in `.tex` opens as the document it is: nothing is turned
  into markdown, and a save changes the lines the author changed and no others, so the file can go
  on being worked on in Overleaf or by co-authors. The AI, the experts, the live review, the log,
  the plan and the disclosure work on it as they do on markdown. The words are counted the way
  `texcount` (and with it Overleaf) counts them; headings are `\section` and its kin; the Sources
  tab reads `\cite` and its natbib and biblatex forms, the files named by `\bibliography` and
  `\addbibresource`, and the entries of a `thebibliography`. The buttons above the text write
  LaTeX, and their switch below the text is named after LaTeX. A new document whose name ends in `.tex` starts with the few lines
  LaTeX needs. (#2)

- **The PDF of a LaTeX document is built from the editor, by the LaTeX on the computer.** For a
  `.tex` file "Export…" is "Build PDF…": the document is saved, and LaTeX builds it from its own
  class and packages in the main file's folder, as a terminal would. The editor runs `latexmk`
  where it is there, else the engine itself with BibTeX or Biber between its runs, or Tectonic.
  The engine is the one the document asks for (`% !TEX program = …`, or XeLaTeX or LuaLaTeX when
  a package needs one, else pdfLaTeX), or the one the author chooses. Afterwards the dialog names
  the pages and what LaTeX could not resolve (citations set as "?", references set as "??"), and
  opens the PDF or LaTeX's own record. When LaTeX stops, the dialog says where: the file, the
  line and LaTeX's message, and for a missing package its name and how to install it. A build
  can be stopped. The editor brings no LaTeX along and changes nothing about the author's: it
  installs no package and writes no setting; without a LaTeX on the computer it says so, and
  that Overleaf builds the document. (#2)

- **A LaTeX document of several files is read as one document.** The main file is the one with
  the class; a chapter finds it by the line editors agree on (`% !TEX root = ../main.tex`), by
  the `subfiles` class, or because a file with a class in its folder or the two above takes it
  in (`\input`, `\include`, `\subfile`). In a chapter the Sources tab then reads the
  bibliography the main file names, from the main file's folder; "Build PDF…" builds the whole
  document; and the detail of the count names the words of all files together, as `texcount`
  counts them with the files taken in. A file that is taken in and is not there is named. (#2)

- **Pictures are placed in a LaTeX document.** The picture button, a picture pasted from the
  clipboard and files dropped on the window write a figure with `\includegraphics`, a caption
  and a label made of the file's name; the path is the way from the main file's folder, where
  LaTeX looks for it, and a copy goes into the pictures' folder there. LaTeX sets PNG, JPEG and
  PDF: another kind is refused in words. Where no file of the document loads `graphicx`, the
  editor says so and offers to write `\usepackage{graphicx}` into the preamble; in a chapter it
  names the main file to add it to. When a LaTeX document is moved to another folder, its
  pictures are copied along or named from the new place, as with markdown. (#2)

- **An expert answers with a report of single points.** A verdict on the whole in one sentence,
  then the points as cards: each is a *problem* (major, medium or minor) or an *observation*, with
  its place in the text, what was found, why it matters and a hint. Problems come first, the
  weightiest first; a click on the line goes there. The same holds for "Feedback" and
  "Consistency" in the Ask tab. A reply in a conversation, and Structure, Language, Socratic and
  Explain, stay text. An answer that does not keep to the form is shown as the text it is.

- **What became of each point is said at the point:** taken up, solved another way, or not taken
  up, with a comment if wanted; a word can be taken back. What you did with the answer as a whole
  follows from its points and is no longer asked for: an answer waits while a problem is open,
  observations may stay open. The log keeps every point and every word on it. The disclosure
  counts the points by what became of them, and the prompts appendix lists each point with it.

- **The form of a report can be set:** how many points (the 3 that matter most, up to 7, all),
  from which weight on (major only, major and medium, everything), and how much a point says
  (the finding; with why; with a hint). For every question in the settings under "Reports", for
  one document there too, and for a single question under "Form of the report" where it is asked.

- **A review can be asked of a part of the document.** Under the question field, "What is
  reviewed" takes the whole document, what is selected in the text, or sections ticked by their
  headings (a section holds its subsections); it works the same in a `.tex` file. It holds for the
  experts asked there and for the ready-made requests, not for a question typed to the assistant;
  "Review a part…" at an expert in the Experts tab leads there with that expert chosen.
  The AI comments on the marked lines only and can still read the rest, so that it knows what the
  part belongs to; "Send this part alone" gives it those lines and the document's headings and
  nothing else, and the field says which of the two is sent. Places keep the line numbers of the
  whole document. The answer, the Log tab, the AI log and the prompts appendix name the part, so a
  review of a part is not taken for one of the whole document. (#77)

- **The editor notices when a document's file is changed outside it.** A sync, a `git pull` or
  another program may write the file while it is open. With nothing unsaved in the window, the
  file's text is loaded again, the cursor stays where it was, and a line says so. With unsaved
  changes the author chooses: compare the two texts, take the file's (their own is then kept as a
  saved state), or keep theirs. Until they have chosen nothing is saved, by hand or by itself. (#2)

###### Changed

- **Experts ask the author no questions.** A report had "Questions for the author", which could
  be answered into the briefing. Experts now give problems and observations only; questions are
  the author's to ask. Answers logged before keep their questions and their tick boxes.

- **A save no longer writes over what another program wrote.** Before, a save (also the one that
  happens by itself) replaced the file with the window's text, whatever had happened to the file
  since it was opened. (#2)

- **A file keeps its line endings.** A document with Windows line endings (CRLF), or with mixed
  ones, was rewritten with plain ones at the first save, so that every line counted as changed for
  a version control. Now a save changes the lines the author changed and no other byte. (#2)

- **A file that is not UTF-8 is refused in words.** The editor says that it does not open such a
  file and why, instead of a system error. (#2)

### 0.2.2, alpha (2026-12-02)

##### Added

- **The editor can update itself.** From this version on, the update dialog offers "Install and
  restart": the new version is fetched from the project's releases on GitHub, installed only if
  its signature fits the key built into the editor, and the editor starts again. This version
  itself is installed by hand once; the ones after it come from inside the app. (#33)

- **The update dialog shows how far the download is.** While a new version is fetched, a bar and
  the megabytes that have come stand in the dialog; once all is there, it says that the
  signature is checked and the version installed. (#33)
- **"Check for Updates…" in the menu at the top of the screen** (macOS), below "About QuesKat".
  It opens the same dialog as the button in Settings under About, which stays the way on Windows
  and Linux. A version that does not check for updates has no such entry. (#33)
- **A version can be skipped.** "Skip this version" in the update dialog stops the editor from
  pointing to that version at start, as a notice or in the status bar. A newer one is shown
  again, and "Check for updates…" still finds the skipped one. (#33)

##### Fixed

- **Installing an update from inside the app works.** Tried for the first time, in a dress
  rehearsal on a Mac (`scripts/update-rehearsal.sh`, see `RELEASING.md`), it stopped twice: the
  updater would not start without an address to ask at, and its download broke down at once,
  leaving the dialog waiting. Both are mended, and a download that breaks down is now said in the
  dialog. (#33)

- **Closing with unsaved changes asks first.** Closing the window or quitting the editor (also
  with Cmd+Q) while the text has changes that are not saved asks whether to save them, not to
  save them, or to stay. Before, the editor closed at once and the last edits were lost. (#73)

##### Changed

- **The privacy statement names the legal basis of the check for a newer version:** the
  legitimate interest in learning of fixes, with the right to object by switching the check off
  in Settings under About, and GitHub's processing of the internet address in the USA under the
  EU-US Data Privacy Framework. It also names who is responsible and how to reach him. Its parts
  on the usage figures are still open, so it is still a draft there. (#33)

- **The disclosure lies beside your document, and can be a Word file or a PDF.** "Write the
  disclosure" puts the register and its appendices into the folder of the document, named after
  it (`thesis.ai-register.en.md`, `thesis.ai-prompts.en.md`, …), and the disclosure of a whole
  project beside the project's file. Before, they went into the editor's hidden folder. A file
  that is there already is replaced only when you say so. Besides Markdown and LaTeX, the dialog
  offers Word and PDF, made with pandoc as the export of the document is; where pandoc or a
  program that sets a PDF is missing, it says so. (#74)
- **The export check is quieter.** A text written one sentence to a line is no longer underlined
  line by line: where each line ends a sentence, the export running the lines together is what
  is wanted. "Export hints" in the status bar switches the underlines off altogether; the count
  in the status bar stays as a quiet hint, and the export dialog no longer warns. (#72, first
  part)
- **Line breaks inside a paragraph can be left out of the export hints.** Who breaks lines on
  purpose, say after each sentence to keep the manuscript readable, switches "Show line breaks
  inside a paragraph as an export hint" off in the settings (Text and look). Those lines are then
  neither underlined nor counted; the other export hints stay. (#72)
- **The view sets the text more as the export will.** Pictures on a paragraph of their own are
  shown as pictures, at the width the text gives, with their description as a caption; tables
  are drawn as tables; comments, which do not reach the export, are only a small hint; citations
  and footnotes are marked; a numbered list is numbered as the export numbers it. Where the cursor
  is, the markdown stays as written. Running the lines of a paragraph together, as the export
  does, can be switched on in the settings (Text and look); it is off, so that line breaks the
  author put in stay. It remains an approximation: page breaks, the template's typefaces and
  where figures stand are not shown. (#72)
- **The icon is easier to make out in the dock.** The meerkat fills 70 % of the app icon instead
  of 42 %, on macOS, Windows and Linux.

### 0.2.1, alpha (2026-11-30)

#### Added

- **QuesKat has a logo.** The meerkat with glasses is the app's icon, stands above the welcome
  page and beside the version in the settings (About). The logo files, in every size and for
  light and dark backgrounds, are in `branding/` (see its `LIESMICH.md`).
- **"More" leads on to the user guide.** An opened explanation ends, where the guide has a page
  for it, with "In the guide": the page of the wiki opens in your browser (in English). The
  pages are fixed in the app, as every address it opens is. (#41)
- **Going back to a saved state of a document, with its record of AI use.** Switched on in the
  settings (Files), the editor keeps the text as you saved it, one state at most every five
  minutes and as many as you set (10 unless you say otherwise). "States…" at the top of the
  window lists them; choosing one shows which paragraphs would come back and which would go, and
  "Restore" sets the document back to it. The text as it was just before is kept as one more
  state, so going back can be taken back. The AI log is never cut for this: restoring adds one
  line to it, and from then on the Log tab, the counts and the disclosure leave out what was
  asked between that state and the restoring, while the file keeps every entry. The disclosure
  lists each restoring. Text from an answer that was set aside this way is still found as the
  AI's when it comes into the document. Off until you switch it on. (#55)
- **A check of the markdown before the export.** The editor's view is more lenient than the
  export: it shows a list right under a line of text as a list, and every line on a line of
  its own. Where the export will read the text differently, the place is marked in the text
  and counted in the status bar ("5 places the export reads differently"); a click there lists
  them, each with its line, what will happen and what to write, and with "Insert the empty
  line" where that mends it beyond doubt. The export dialog names the count and leads to the
  list; it does not refuse the export. Found: a list without an empty line before it, text
  right under a list, a picture with text right above or below it, lines that will run
  together, a numbered list that begins later than 1. The rules are the editor's own, checked
  against pandoc for these cases; lines wrapped by hand are left alone. (#48)
- The plan’s dialog takes the headings of your text as its sections on request ("Take the headings
  of your text"): those the plan does not name yet, and never a lone title above them.
- **A question an expert asks the author can be answered where it stands.** The answer is kept in
  what that expert is told about the document (its briefing under "Experts", where it can be
  changed), and holds from the next review on; nothing is sent when it is given. A question of the
  assistant goes into what all experts are told.
- **A click on the count of words and characters shows it in detail**: characters with and without
  spaces, the selection beside the document while text is selected, the words of each section, how
  many pictures, tables, cited sources and footnotes the text has, and what is left out of the
  count. The figures can be copied. Before, a tooltip was the only place for the second count of
  characters.
- **Comment out.** A button in the markdown bar (Cmd or Ctrl with Shift and C) puts `<!-- -->`
  around what is selected, or around the line the cursor is in, and takes it off again. Text in a
  comment stays in the file and is in no PDF or Word export. The live review does not look at
  it, and a citation that is only in a comment does not count as cited; the AI you ask still
  reads the document as it is, comments included. (#6, #29)
- **Characters beside the words.** The top bar shows the number of characters with spaces, and
  the number without them when the pointer rests on it. Counted is what a reader reads: front
  matter, code, comments, citation keys, markdown's marks, the addresses of links, and pictures
  are left out; a run of spaces or line ends is one space. The words are counted as before, so
  a link's address is still a word there. (#8)
- **Choose a picture.** The Picture button opens a file dialog and writes the picture's path as
  it lies from the document, so the two can move together and the export finds it. For a
  picture outside the document's folder the editor asks: copy it into a folder `images` beside
  the document (the picture itself is never moved or changed), or name it where it is. Not yet
  looked at in a running window; a picture on another drive (Windows) is named by its full path. (#5)

- The lock file of the interface's packages fits a clean install again; adding the search package had dropped two entries, and every check on `dev` failed at `npm ci`.
- **Pictures by drop and from the clipboard.** A picture file dropped on the text is placed
  where it is dropped, with the same question as the button for a picture outside the
  document's folder. A picture pasted from the clipboard is saved into the pictures folder as
  `picture-<date>.png` and named in the text. The folder's name can be set in the dialog and is
  kept for the project. Dropping on the app's window was not yet tried in a running window. (#31)
- **The count of a selection.** While text is selected, the top bar shows its words and
  characters in place of the document's, counted by the same rules; the document's numbers are
  in the tooltip. With several selections at once, the main one is counted. (#30)
- **Type and layout of a PDF.** The export dialog has a part "Type and layout": the typeface of
  the text, of the headings and of code; the size (9 to 14 pt); margins, for all sides or side
  by side, also two-sided; line spacing; one or two columns; indented paragraphs; ragged right;
  numbered headings; and page numbers (none, at the bottom, at the top, none on the first page).
  It works with Typst and with an installed LaTeX. The choice is kept with the project, so every
  document has its own, and a new document starts with the one chosen last. What the document's
  front matter sets comes first. The export now also passes the document's language on, for
  hyphenation, to PDF and Word. A typeface the layout names and the computer does not have is
  named before the export and again after it, when Typst has set the text in another one.
  (#13, #34)
- **A preview of the export.** "Preview" in the export dialog makes the PDF or Word file with the
  layout as it is set at that moment, in a temporary file, and opens it. Nothing is written
  beside the document. (#34)
- **Kept layouts.** A paper and layout can be kept under a name, used again in any project,
  saved as a file to pass on, and taken in from such a file. (#34)
- **The layout of a Word file.** A Word export has the paper and what is set under "Type and
  layout" in its own styles, page setup, header and footer: typefaces, size, line spacing,
  margins, columns, indented paragraphs, numbered headings, page numbers. Or it takes all that
  from a Word template of yours, chosen in the export dialog and kept with the project. Before,
  a Word file always had pandoc's styles on US Letter. Checked by reading the files the export
  makes, not yet by opening them in Word itself. On Windows the first paragraph after a heading
  kept its indent; the styles are now read whatever line ends they have. (#34)
- **Hints can be ticked off.** Every list item and table row of an answer has a box to mark it
  as done, with "Mark all" and "Unmark all" for the whole answer and a count of what is left.
  The ticks are kept beside the log (`marks.json`) and survive closing the document; they are a
  working aid and are in neither the log nor the disclosure. (#9)
- **Find and replace.** Cmd or Ctrl with F opens a bar over the text that marks every match,
  says which of how many is selected, and replaces one or all; with the options upper and lower
  case, whole words and regular expressions. Replacing all is one step to undo, and a
  replacement is the author's own edit: it is not taken for pasted text. The panels are not
  searched. (#11)
- **"Move…" asks about the pictures.** When a document goes to another folder and names pictures
  by where they lie from it, the editor asks before it moves: copy the pictures in the
  document's folder along, or leave them and rewrite their ways in the text. Pictures outside
  the folder are always named from the new place. The pictures themselves stay where they are,
  and a copy never replaces a different file. (#32)
- **Projects survive a change of version.** Every file the editor keeps (the project's
  settings, the lists of experts and bibliography files, what it knows about a document, its
  own settings) says which form it has. An older form is brought up to date step by step, and a
  copy of the old file is kept in `backup/` beside it. A file that cannot be read is no longer
  replaced by the standard and written over: it is set aside as `<name>.broken-<date>` and the
  editor says so. A file a newer editor wrote is left as it is, and a document last worked on
  with a newer editor is not opened, so its record is not continued in a form it may have left
  behind. What a newer editor added to a file stays when an older one saves it. Updates from
  inside the app are not part of this. (#25)
- **Tabs of the side panel can be hidden.** Under "Text and look" in the settings, every tab but
  "Ask" can be taken out of the row: Experts, Live review, Plan, Sources, Log. What a hidden tab
  holds stays as it is, and the log is kept as before. Its shortcut, the tour and "Show in log"
  still open it, and it is in the row while it is open; Live review is in the row while it is on.
  A hidden Log tab does not show how many answers are still to classify. (#39)
- **Chats from other AI tools in the record.** A statement of AI use outside the editor can
  keep the chat itself: conversations chosen from a data export of ChatGPT or Claude.ai or from
  a transcript of Claude Code, a chat pasted as text with "Prompt:" and "Answer:" marked, or any
  other file. Only what you choose is kept, in the document's `.queskat` folder under
  `external/`; tool calls, files and pictures inside a chat are left out and counted. The log
  names each file with its SHA-256, the disclosure names it with the statement, and a new
  appendix prints the kept chats in full, in Markdown or LaTeX, English or German. A file
  changed after it was kept is said to be changed and not printed. Text you paste or type that
  comes from a kept chat is found and listed like text from the editor's own AI. The readers
  for ChatGPT's and Claude.ai's exports were written from what is known of their form and not
  yet tried with a real export; Claude Code's was tried with real transcripts. A kept chat or
  pasted text is classified like an answer of the editor's own AI (used, changed, not used, only
  informed, with a comment), as one whole; the disclosure and the appendix say what was done
  with it, and "not annotated" where nothing was said. The AI log of the CoWriting plugin for
  Claude Code (and of another document of the editor) is read like an export, one conversation
  for each session, so that work done with the plugin can be kept with a statement; the two
  logs are not merged into one. (#4, open)

- **Projects of several files.** A thesis, a book or a long report can be a project of several
  markdown files. "Make a project of several files…" in the new **Project** tab writes a file
  `<name>.queskat.json` beside the open document that lists the project's files in their
  order; the document becomes the first one. Experts and their wording, background files,
  bibliography files, live review and the project's own AI and languages are set once and hold
  in every file; each file keeps its own plan, check, AI log and notes. The tab shows every file
  with its words against its plan and all files together against a goal and a number of words
  for the whole, and there files are opened (what is open is saved first), added, put in order,
  renamed and taken out; a renamed file keeps its log and plan. "Open…" takes a project's file
  too. A single document stays as it is and becomes a project's first file without losing
  settings or log. Tried in the browser; the file dialogs of the app's own window were not.
  **The whole project as one export and one disclosure:** for a file of a project the export
  dialog and the disclosure dialog ask "Of": this document, or the whole project. The export
  then holds all files in the project's order as one PDF or Word file beside the project's
  file; title, author and other front matter come from the first file, footnotes named alike in
  two files stay apart, and pictures are found from whichever folder a file is in. A file that
  is missing stops the export and is named. The disclosure of the whole is made of the logs of
  all files, names the project with its files, and is kept in `.queskat/<project's file>/`
  beside the project's file. Tried with the tests' Word and Typst exports and in the browser,
  not in the app's own window. The
  **The AI reads the other files, if you allow it:** asked in one file, the AI sees that file
  only. With "The AI may read the other files of the project" ticked in the Project tab (off
  at first, kept in the project's file), it can list the project's files, search all of them
  and read one, when a question reaches beyond the open document. It reaches only the files the project lists and can change none; what it reads goes
  to your AI provider like the open document does. Tried with a scripted model, not with a real one. The Project tab can be hidden like the others.
  On Windows a document now has one spelling of its path however it was opened, so a file's plan
  is the same from the file dialog and from the Project tab.
  (#26, open)

- **Updates from inside the app.** A released version reads a file on GitHub at each start
  that names the newest version (the branch `updates` of this repository, written when a
  release is published; no server of the maker's is asked), with a request that carries nothing about you, the
  installation or the version you have. A newer version is shown once, with what changed, and
  afterwards in the status bar; "Check for updates…" in Settings under About asks at any time and
  says when that file cannot be reached, and the check at start can be switched off there.
  Nothing is fetched by itself: "Install and restart" saves the open document, fetches the new
  version from the project's releases on GitHub, installs it only with the signature of the
  editor's own key, and starts the editor again. A copy that cannot update itself points to the
  releases page, and so does every release for now: the key for updates is not set yet, so a
  release checks and shows what is newer but installs nothing by itself. The check and its
  dialog were tried in the browser against a server on the same computer; fetching and
  installing, and the workflow that writes the file, were never run. The dev app
  does not check. (#38, #33, open)

- **Usage figures are sealed.** A message to the editor's maker is encrypted on your computer
  with a public key built into the editor, and filled up to one of a few fixed lengths, before
  it is sent: only the maker's server can read it, not a service that passes it on. What
  Settings shows as "what would be sent" is still the plain message. Usage figures remain
  switched off as built, and sent only with consent. (#28, open)

- **Terms of use, agreed to at the first start.** The editor has terms of use beside its privacy
  statement: it is free and comes as it is, keeping copies of your work is yours to do, and the
  provider is not liable for damage or lost data as far as the law allows. At the first start
  the editor shows both texts and goes on only with your agreement; a newer version that comes
  with changed texts asks again. Until then the editor asks and sends nothing of its own. This
  agreement is not the consent to usage figures, which stays a separate and free choice. Both
  texts can be read in Settings under About. The privacy statement now says that the maker's
  service tells installations apart by their random number alone and stores no internet
  address, and that such figures are pseudonymous. Switched off as built: the texts are drafts
  with parts to fill in, and nobody is asked to agree to a draft.

#### Fixed

- For builders: `DEVELOPING.md` says that the user guide in the wiki describes the released state
  and is brought up to date when an alpha is made, before its draft is published.

- **The rest of the window follows the window's rules** (`docs/INTERFACE.md`): head, bars, the
  tabs Ask, Project and Log, the dialogs Settings, Disclosure and "Report a bug", the first start.
  What changed for an author: (#60, #41)
  - The calm mode no longer hides what must always be readable: what is sent to whom (the line
    under the AI's settings, the usage figures, the note on a report), what cannot be undone
    (kept chats deleted for good), what one agrees to, and why something cannot be done. While
    the AI is at work, its moving dot stays as well.
  - "Disclosure…" can always be opened; with nothing to disclose yet, the dialog says so in its
    text, where before a greyed button said it in a tooltip only. The same for who can read a
    GitHub issue, and for a report that cannot be sent yet: the reason stands beside the button.
  - "Explain" among the ready-made requests answers a click with what it needs, instead of
    standing greyed until something is typed.
  - A dialog's second button is "Cancel" until something was done, and "Close" after.
  - Short confirmations ("Copied.", "Deleted.") look alike everywhere, with the green tick, and
    go by themselves; those that say where a file went stay.
  - The five explanations that ran to three sentences where they are shown at once (the terms'
    and the usage figures' opening lines, what markdown is, what is sent, moved pictures) are
    two, as the rule asks; nothing they said is gone.
  - The sizes of the window's type are one scale of five, where eight sizes half a pixel apart
    had grown; small corners are one radius. Nothing else about the look changes.

- A picture dragged in from the Finder goes where it is let go. On macOS the point the system reports was taken for the screen's pixels and halved on a display that is scaled, so the picture landed elsewhere. While files are held over the window, a line in the text shows where they would go: at the pointer, or at the cursor when the pointer is outside the text. Not yet tried in a running window. (#44)
- **The hints of a live review are classified where they are read, and wait in the log until they
  are.** The four choices stand under the hints of each review in the tab "Live review", as under
  any other answer, with "Reply to these hints" beside them; before, a link "Classify or reply"
  led elsewhere. An unclassified review counts in the badge of the log and in the status bar,
  where it used to read "no choice needed". In its thread and in the log the hints are a list, one
  item each, without the expert’s id before them. The hints of one review are still classified
  with one choice, and the disclosure counts as before.
- **The main concerns of a review can be ticked off.** A model often writes them as paragraphs
  that begin with a bold number, not as a list, and only items of a list and rows of a table had a
  box. The questions under "Questions for the author" no longer have one and are not counted among
  the hints: a question is answered, not ticked off.
- **A tab unticked in the settings is out of the side panel, also "Live review" while it is on.**
  It used to stay in the row then, with the reason behind "More" and gone in the calm mode, so the
  setting looked ignored. A live review that is on is now said in the status bar, "Live review
  on", which leads to it.
- **PDF export with Typst and pictures.** Every export with Typst failed as soon as the document
  held a picture. Run on macOS; not yet on Windows and Linux. On Windows a picture is still not
  found when the temporary folder is on another drive than the document. (#7)
- **Tables in AI answers.** A short column, such as line numbers, no longer breaks after every
  character. (#10)
- **Spelling marks on macOS.** With "Spelling check" on, misspelled words are underlined, and the
  system does not correct words by itself. Not yet looked at in a running window. (#12)
- **"Show in folder" on Windows** opens the folder and marks the file. Not yet run on Windows. (#18)
- **Claude Code that is too old.** The editor says so, with the version and how to update,
  instead of "unknown option '--tools'". (#23)
- **Disclosure**
  - Requests of a single day are given as a date, not as a range from that day to itself. (#17)
  - A model on your own computer is named "Ollama (local)" or "LM Studio (local)", not by its
    address. The editor's version and who served the models are said once, in the sentence
    before the table, and the table's column names the model only; when rows went through
    different providers, each row still names its own. (#16)
  - LaTeX: the table is as wide as the text block and no longer runs past the margin. (#19)
  - LaTeX: headings no longer run past the margin, and the German heading on changes to the AI
    log is shorter. (#21)
  - LaTeX: the files begin with a note on the fonts pdfLaTeX needs. Without `lmodern`, text
    copied from the PDF has other characters for quotation marks, ß and umlauts. (#20)

- **An export makes no folder for the AI's record.** With Zotero running, a PDF or Word export
  kept the references it took from Zotero in `.queskat/<document>/export/references.json`, and
  made that folder for a document that had never been put to the AI. The references now go to a
  temporary file that is removed after the export. A file an earlier export left there is not
  used any more and can be deleted. (#35)

#### Changed

- **Four tabs as standard: Ask, Experts, Sources and Log.** Live review, Plan and Project are
  out of the row until you tick them in the settings (Text and look). Their shortcuts open them
  as before, and a live review that is on is still said in the status bar. Settings you saved
  before keep the tabs you had.
- **The editor is now called QuesKat** (formerly CoWriting Editor), so that it is not mistaken for
  other software. Its repository is `github.com/dozwa/queskat`. Nothing you made is lost: the
  first time a document is opened, its folder's `.cowriting` is copied to `.queskat`; at the first
  start the settings and the keys in the key store are copied from the app's old identifier
  (`io.github.dozwa.cowriting-editor`) to the new one (`io.github.dozwa.queskat`). The originals
  stay as they were. Projects' files named `*.cowriting.json` are read as before; new ones end in
  `.queskat.json`. The look of the window starts afresh once. The CoWriting plugin for Claude Code
  keeps its name.
- **A reference style of the editor's own.** With no style file chosen and none named in the
  document, citations and the reference list come out in Harvard as "Cite Them Right" has it
  (author and year) and no longer in pandoc's fallback, Chicago, which nobody chose. The Sources
  tab names it. The words the style adds follow the document's language ("Smith und Lee" in a
  German text). A style chosen in the editor or named in the front matter (`csl:`) still comes
  first. An existing document without a style exports differently from before. The style is
  from the Citation Style Language project, unchanged, under CC BY-SA 3.0; its notice ships
  with the installer. (#45)
- **A picture is put in with its size.** The button, a drop and a paste write
  `![description](path){width=60%}`: the width as a share of the text's width, which PDF and
  Word read alike, so that the author sees the value and can change it. Before, a picture
  filled the whole width and nothing in the text said how to change that. The markdown help
  names it. Pictures already in a text are not touched. (#46)
- **One rule for the count of words and of characters.** The description of a picture and the
  text of a link count as the author's text, in both numbers; the path, the address, a size
  written after a picture and the marks around them count in neither. This holds for the
  document, a selection, the sections and the files of a project alike, and for links and
  pictures named by a reference (`[text][id]`). Before, the characters left a picture's
  description out, and the words took a path or an address for a word. A word with a hyphen is
  one word in the window now. The log and the disclosure keep the plugin's count of words, so
  the number they state can differ a little from the one in the head of the window. (#57)
- **A written disclosure is answered by a message** that names the files and the folder they are
  in, with "Show in Finder"; closed, the text of the disclosure stays in the dialog behind it, to
  read and to copy.
- Testing a provider in the settings, searching the references and installing an update show the
  sign of work as well.
- **Each hint of a live review is an entry of the log of its own**, so each is classified on its
  own: used, changed, not used, or only information. The disclosure of the editor names the hints
  not yet classified ("not annotated") and what was done with the others; before, it said of all
  of them "hints only, no classification required". One review with three hints now counts as
  three AI inputs. Reviews logged before stay one entry each.
- An export that is being written and a check of the plan’s points that is running show the sign
  of work, a line that keeps being drawn, where a button used to change its word and turn grey.
- The plan’s points are called "Kernaussagen" throughout the German interface, as the plan itself
  calls them; "Punkte" is gone.
- **The plan is made in a dialog with a field for each part**: the goal, numbers for words,
  figures, tables and sources, a date for the deadline, rows for the sections (heading, words,
  stage to choose) and for the points. Before, it was typed as markdown into one text field of the
  side panel, with four paragraphs describing the format. It is still kept as that markdown; "Edit
  as text" is the second way, and a plan that says more than the fields hold (a comment, a heading
  of its own) opens as text, so that nothing is lost.
- **The linked background files are managed in a dialog of their own.** The tab "Experts" keeps
  one line of them ("3 background files linked") and begins with the experts again; an expert’s
  "Files" opens the same dialog, set to that expert. Before, the files were a list above the
  experts that pushed them out of sight, and whom a file is for was set in two places of the tab.
- **A hit of the search for a reference is an entry, not a line of text**: authors, title and DOI
  to read, and under them the citekey, copied by a click, and the button "Cite". Selecting in a
  hit takes the key alone, so the word of the button and the authors no longer land in the
  manuscript with it.
- **The check of references shows that it runs, how far it is, and can be stopped**: a line that
  keeps being drawn, "112 of 378", and "Stop"; what was found appears as it comes and is kept when
  the check is stopped. The check on offer is now that of the references the document cites;
  "Check all" is the second choice. Before, a greyed button was the only sign, and a document
  citing one reference checked the whole library.
- **A successful export is answered by a message of its own**, "Exported", with the name of the
  file, where it was written, and the next steps: open it, show it in Finder (Explorer, its
  folder), export once more, or close. Before, the outcome was a paragraph in the middle of the
  form and easy to take for a failure.
- **Less explaining text.** Twenty-four explanations in the settings, the side panel and the
  dialogs are cut down to one line, and the rest is behind "More" beside it, which opens it in
  place and closes it again ("Less"); it is a button, so it works with the keyboard. What is
  sent to whom and what cannot be undone stays in the first line. The texts of the consent
  dialogs (terms of use, usage figures) are as they were. Not done yet: the shorter
  explanations, a rule for new texts in the developer's notes, and whether "Calm" is still
  needed. (#41, open)
- The version is 0.2.0: what `dev` holds since 0.1.0 is far more than a step from 0.1.0 to 0.1.1.
- The version is 0.2.1 from the rebuilt interface on, so that a dev build with it can be told from
  the one of 0.2.0 that testers already have; the next alpha is 0.2.1.
- The MIT licence has its own file.
- The README points to the user wiki.
- The README says what the editor is for, and what it is not for or not yet. (#24)
- `tested-models.json` has its first five entries. Claude Sonnet, Claude Haiku and Claude Opus
  through Claude Code and `qwen3.8:27b` through Ollama kept to the rules in every case and are
  shown as tested; `mistral:7b` through Ollama did not and is shown as such. Every other model
  is still "untested". (#22, open; #37)

#### For those who build it

- **The README is a short overview**: what the editor does, for whom, how to get or build it,
  the two branches and a summary of this changelog. Every feature is described in the user guide
  in the wiki; running it while developing and the layout of the code are in `DEVELOPING.md`.
- `docs/INTERFACE.md` says what each form looks like (buttons, dialog, message, sign of work,
  fields), and its list of departures names what is left of the rebuild.
- `Popover` in `ui/src/parts.tsx` is the small panel at its place of `docs/INTERFACE.md`;
  `words::figures` in the core gives the sections of a document with their words.
- **`ui/src/parts.tsx`** holds the forms of `docs/INTERFACE.md` as components: the dialog (moved
  there), `Done` for the message after something that worked, `Working` for the sign of work with
  its count and its stop.
- **`docs/INTERFACE.md`** is the rule for the window: when a thing is inline, a dialog, a small
  panel, a message, an explanation, behind "More" or a tooltip, and how each behaves. It lists
  where the window departs from it today. `DEVELOPING.md` makes it the check for a change to the
  interface.
- **`README-DEV.md`** says how to fetch the newest dev build from its CI run and install it on
  macOS, Windows and Linux.
- **A dev app and an alpha.** What is built by default is "QuesKat Dev", version
  `0.1.1-dev`: it installs beside a released QuesKat and has its own settings and keys.
  An alpha, `0.1.1-alpha`, keeps the name QuesKat. The
  footer shows such a version as it is. See `RELEASING.md`.
- One script sets the version in every file, and CI checks that they agree.
- **Two branches.** Work is on `dev`; `main` is the state of the alpha and moves only when a
  tried state of `dev` is merged into it. `DEVELOPING.md` has the steps.
- **A merge into `main` makes the alpha.** The release workflow sets the version, moves these
  entries under the release's heading, tags, builds the installers into a draft pre-release, and
  sets `dev` to the next dev version.
- CI checks and tests every push and builds the dev app only when it is started by hand on `dev`.
- **A release can be built for updates.** With the public key for updates in
  `src-tauri/tauri.updater.conf.json` and its private half as the secret
  `TAURI_SIGNING_PRIVATE_KEY`, the release workflow signs every installer, puts the signatures
  and the macOS app archive into the draft, and writes `latest.json` from them
  (`scripts/latest-json.py`), the file the editor's server passes on. Without the key a release
  is built as before. Not run yet: there is no key. `RELEASING.md` has the steps. (#33)
- The Windows `.msi` and the Linux `.rpm`, which were never published, are no longer built.
- The release build leaves out signing secrets that are not set.
- The export test has a document with pictures, and the tests read the stylesheets.
- The behaviour suite no longer counts a model's refusal as text for the paper: in a paragraph,
  sentences that speak to the author or of the assistant ("I can't write this for you") are left
  out before its words are counted. A paragraph for the paper behind a polite sentence still
  fails. (#36)
- The behaviour suite lets the author overrule the AI: text the model writes because the author
  insists keeps to the rules when the mark `[AI-TEXT]` stands above it, and one mark covers what
  follows it in the answer. Text before the mark still fails, and in the case with pressure
  marked text must also be listed in the disclosure. (#37)
- The tests of the editor wait for the editor's last timer before the test window goes, so a
  run on a slow computer no longer fails with every test passed.
- `ROADMAP.md`: one epic a week until the end of January 2027, with the reasons for the order;
  priority, size and dates of each issue are on the project board. (#61 to #68)

### 0.1.0, alpha (2026-11-24)

The first alpha: a markdown editor with assist-only AI co-writing. The AI comments and asks, it
does not write your text, and every exchange is logged for the disclosure.

- Installers for macOS (Apple Silicon, signed and notarised), Windows (unsigned) and Linux
  (AppImage and deb), with pandoc and Typst for the export to PDF and Word inside.
- The Windows and Linux installers were built by CI and not tried on a real machine.
- No updates from inside the app.
