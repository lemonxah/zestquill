<p align="center"><img src="images/zestquill-logo.svg" width="420" alt="ZestQuill"></p>

# zestquill

Book editor for Linux. All chapters of a book stand in one long page. Characters, the world and the storyline have pages beside it. A book can be written alone or as a role play in turns with an AI model: one that runs on this computer, or Claude, Gemini or Grok. A book is a folder with text files that other programs can read.

## Install

- Arch Linux: the package `zestquill` in the AUR, for example `yay -S zestquill`.
- `just install` builds a pacman package from this folder and installs it.
- `just uninstall` removes it. Books and settings are kept.
- `just build` only builds the program: `target/release/zestquill`.

## Start

- `zestquill` shows the list of books.
- `zestquill BOOK.quill` opens a book. A folder of a book works too.
- Every book has its own window. A book that is open cannot be opened a second time.

## The window

- The bar on the left has the sections: Chapters, Scratch pads, Idea and storyline, Characters, World, Events, Story lines, Notes. Below are the search, the export, the books and the settings.
- The list beside it shows the entries of the section. A right click or the button with three dots opens the menu of an entry.
- The page in the middle is the whole book. Clicking a chapter goes to it.
- The card of a character or of a page of the world opens on the right. "In the text" lists the chapters in which the name stands.
- The edges of the list and of the card can be dragged.

Chapters are renamed, moved, split, joined and deleted in the menu of the chapter, or in the text: the title above a chapter can be edited there. A chapter that is "Not part of the book" stays in the list and does not count.

The storyline is a tree of points. A point is open, planned or written, and can be linked with a chapter, characters and story lines. Ideas are single lines that can later become a point, a character or a page of the world.

Three lists have a second view, chosen above the list:

- "Outline" (Chapters) shows the points of the storyline as cards below their chapters. A card can be dragged to another place or another chapter.
- "Relationships" (Characters) shows who stands to whom and how, as a list and as a picture with lines.
- "Timeline" (Events) shows what happened when, with the chapter that tells it and who knows it, in the order of the events or of the telling.

The timeline is a drawing or a list. The drawing has a column for each chapter or date and a lane for each storyline:

- Large marks are main events, small ones minor events, diamonds are points of the storyline and entries of the history. Filled marks are written, hollow ones planned.
- A storyline can leave another one at an event and join one at an event. A bar ends a closed storyline, a dashed line is only an idea.
- A click opens the details, a double click the passage or the chapter. A mark can be dragged to another chapter, place or storyline.
- A right click on a mark has the branches, the storylines it touches and its kind. On a free place it makes a new event there.
- The wheel scrolls, Ctrl and the wheel zoom, "Fit" shows the whole book. An empty place or the middle button drags the view.

Ctrl+F finds and replaces in the text, or on the pad that is in use. The button with the ticks lists all places with their chapter and the words around them, and shows what each one becomes. A click on a line goes to the place. "All" replaces only the lines with a tick. Up to 5,000 places are listed.

`@Name` in a card, a page, a point or an idea is a link to the entry with this name. Entries that name each other are listed under "Links". A name that is changed is changed in the links too.

## Scratch pads

A scratch pad is a page to write and correct on before the text belongs to the book. It does not count as part of the book and is not exported. A book can have several.

- The section "Scratch pads" lists them and makes a new one. F7 changes between the page and the last pad. A right click on a paragraph of the page has "Scratch pad before this" and "Scratch pad after this".
- A pad opens in the middle: alone, below the page or beside it. The border can be dragged. "Own window" puts it into a window of its own. The last choice is used for the next pad. The line above the text is its name.
- Every pad has a place in the book. It stands at the top of the pad and as a mark at the edge of the page, and a click on the mark opens the pad. "Show" goes to the place, "Move" waits for a click on the new place, "To the end of the book" puts it behind the last chapter.
- The place stays with its paragraph when other text changes. If the paragraph is deleted, the place goes to the paragraph before it, and the pad says so. The text of the pad stays.
- "Put into the book" writes the text at the place. The pad keeps its text, is marked as used, and its place moves behind the new text. Ctrl+Z takes it out of the book again.
- "Take to a pad" in the menu of the page copies the selected paragraphs, or the paragraph that was clicked, to a new pad. The button with the notebook below a turn of the role play does the same with that turn. The chapter keeps its text. Such a pad has "Back into the chapter" in place of "Put into the book": it replaces the passage with the text of the pad. If the passage was changed in the chapter meanwhile, both versions are shown and one of them is chosen. A passage that is on a pad already opens that pad.
- "Move" and "To the end of the book" end the tie between a pad and its passage. The pad then has "Put into the book" again. The tie also ends when the chapter is split inside the passage or deleted.
- "Send to the role play" writes the text at the place as your turn, and the other side answers there. The pad keeps its text. The button is off in a book that is written alone, without a model and while an answer is written.
- "Ask" opens the side chat for questions as of the place of the pad. What is selected is quoted into the field. In a window of its own, the pad has the side chat beside it, and F8 opens and closes it there.
- "Check" has the next word that is not known, "Check against the book" and "Check facts", see below.
- The card of a character or of a page of the world that is open beside a pad separates what the story did before the place of the pad from what comes later. A relation that was found in the text also shows how it is at this place.
- Closing a pad keeps its text. Pads that are open in their own windows come back when the book is opened again.

## Spelling

Words that are not known have a wavy line below them, on the page and on the pads. In the fields of cards, pages of the world, ideas and the storyline, and in the field of the role play, they are red. The text is compared with a list of English words on this computer. Nothing is corrected by itself.

- A right click on a marked word shows up to five similar words. A click puts one in its place.
- F4 and Shift+F4 go to the next marked word on the page and the one before, and open this menu. The arrow keys and Enter choose, Escape closes it.
- "Add to the words of this book" and "Add to the words of all books" make a word known. A right click on such a word has "Take out of the words of this book". "Ignore here" removes the mark only at this place.
- The names of the characters, places and other pages of the world are known by themselves, also as "Mara's". On pages of the kind "Language", every word of the text is known.
- The word at the cursor is marked when the cursor leaves it.
- The button "A" with the tick above the page switches the marks off and on. "Settings" has the same switch, and the English of the book: British, American or both.
- Books in other languages have no marks. The language is set in the export under "Front and back" and is English at first.

## Quotation marks

In English books, quotation marks and apostrophes that are typed on the page or on a pad take the form that the book uses most, curly or straight. An empty book gets curly ones. The turns of the role play and the answers of the story get the same form. "New quotation marks" in the settings sets one form for all books. Text that is already in the book, pasted text and the fields of cards stay as they are. Search takes both forms as the same.

## Check against the book

"Check against the book" compares a text with what the book says up to its place, and lists what does not fit. It is in the menu of the page (the selected paragraphs, or the paragraph that was clicked), in the menu of a chapter (the whole chapter) and under "Check" below a pad (the selected paragraphs, or the whole pad). It runs only after this press.

- Compared are the cards, relationships, places, rules and other pages of the world, events, and what the notes from the text say: who is where, clothes, wounds, what happened. Nothing that comes later in the book counts. A pad is compared with the book up to the place of the pad.
- First the program looks by itself for another age, another colour of eyes or hair, people who are dead and act, and names that are spelled in another way. Then the local model compares the text part by part. An entry of the model is only shown if its quote stands in the text and its fact stands in the book. Each one is then compared once more by itself, and it is dropped if the model says that the two fit.
- The list stands below the text. A click on the quote goes to it, a click on the fact opens its page. "Change the page" opens the page with the cursor in the field. "Not a mistake" takes the entry out. It does not come back in later checks, unless the sentence of the page that it was compared with changes. The text is never changed by the check.
- "Changed" beside an entry means that the quote is no longer in the text. "Check again" compares the text as it is now.
- Questions to the co-writer and the side chat go first, the check goes on after them. "Stop" ends it and keeps what was found.
- Without a model, only the first step is done. It knows English words.
- This check and "Check facts" use Mistral Nemo if it is on this computer, also if another model writes: of 16 mistakes that were planted in two test texts it found 10, Rocinante X found 6. If the other model is loaded, the change takes some seconds.

## Check facts

"Check facts" looks up what a text says about the real world, for example when the tide comes or at how many degrees water boils. It stands below "Check against the book" in the menu of the page and under "Check" below a pad, and it runs only after this press. It needs a model, `curl` and the switch "Look things up on Wikipedia" in the settings. The switch is off at first, and the first press explains it.

- The local model reads the text and names up to six statements, and for each one a topic such as "Tide". Names of the cards and of the pages of the world are never offered as a topic, and the model is told to leave out what is made up for the book. In a long text, the six are spread over it.
- The topics are shown in a list below the text. Each one can be changed or left out. Nothing was sent until then.
- "Look up" sends the ticked topics to Wikipedia in the language of the book, for example `en.wikipedia.org`, and nothing else: no sentence of the book, no name and no account. The article with this title is loaded, otherwise the first one that the search finds.
- Wikipedia answers about ten requests in a minute, and a topic takes one to four. If it asks for a pause, the program waits up to a minute and tries once more. A topic that got "no answer" can be looked up with "Check again" later. The topics, the ticks and the articles of the check before are kept there, so only what is missing is sent.
- The program takes the sentences of the article that are closest to the statement. The local model picks the one that speaks about it and compares it with the words of the text. The list shows this sentence and "agrees", "differs" or "not found". A click on the article opens it in the browser, a click on the quote goes to it. "Not a mistake" takes a statement out of later checks.
- For a book with "Keep this book on this computer" (gear, "How this book is written"), nothing is looked up.
- A program with an account, see "Who writes", is never asked for this. Only the model on this computer reads the text and the articles.

## Role play

The panel on the right (F8) writes a book in turns. You write your character, an AI model answers as the other characters, and every turn is text of the chapter. The tab "Side chat" beside "Story" is for questions, see below.

- The start page asks who you are, who the other side is, who else is there, and where it begins. One line for each is enough. What stays empty is thought up. Without an answer to where it begins, a place is drawn from the same list.
- "New people" on the start page, below the turns and in "How this book is written" (gear) sets how often the other side brings in somebody who is not in the scene: never, seldom (about 1 of 20 answers), sometimes (1 of 8) or often (1 of 3). It is kept for each book, at first it is never. Each group of 20, 8 or 3 answers has one such place, drawn by the program. If the place of the story changes there, the person comes in the next answer. An intimate scene leaves it out, and so does a turn in which you bring somebody in yourself. It is a known person who is somewhere else, or a new one. In all other answers, nobody with a name who is not there acts or speaks, and what an answer tells of them is left out. People without a name, such as a waiter in an inn, may be there. Whoever your turn names or your character meets, for example at another place, is always possible.
- Enter sends a turn, Shift+Enter starts a new line. An empty turn lets the other side go on. A wish in brackets at the end stays out of the book.
- The other side does not move your character and does not speak for it. If an answer does so, it is written again, and what is left of it is taken out. What comes after words that were put into the mouth of your character is taken out as well, and the answer goes on from there. Words of the card count as a name: with "A courier from the north", "the courier" is your character.
- The buttons below a turn correct it, write it again, copy it or take it out. Every version of an answer stays and can be chosen again, up to 200 of them. The button with three dots writes several answers again.
- The button with the notebook above the field opens a scratch pad at the place of the role play and takes along what stands in the field. "Send to the role play" sends it from there.
- The line below the tabs names the place where the role play goes on: the end of a chapter, or before or after a paragraph. The list changes the chapter. The button with the bent arrow goes on at the cursor in the text: before the paragraph if the cursor is in front of its first letter, else after it. The button with the arrow down leads to the end of the book.
- In the middle of a chapter, turns and answers are put in one after the other, and the text behind them stays as it is. The model is told what is known at this place. With "Lead up to this", which is on at first, it also gets the paragraph behind it, up to 120 words, so that the scene leads there.
- The buttons at the top of the panel put it on the other side of the page or into a window of its own. The button in that window, or closing it, brings the panel back. On the left side, it stands beside an open card if the window is wide enough. The choice and the size of the window are kept for each book.
- The model knows the genre, the idea, the storyline, the cards, the relationships, the world and the story lines of the book, as far as they matter for the scene. It is told nothing that stands in later chapters.
- "Style" in "How this book is written" (gear) decides how the answers in a role play are written. Story: `Jem opens the door. "Is anyone here?"` Script: `Jem: *opens the door* Is anyone here?` Your own text stays as you typed it apart from the form of the quotation marks, and what is already in the book does not change.
- When your turn leads to another place or to somebody new, a short question goes to the model on this computer first: where your character is now, and who is spoken to. The one who is spoken to answers first, also somebody without a card, such as a guard at a gate. This is left out when a hosted program writes the answer and in co-writer mode.
- "Answers" is the length that is asked for: short, medium or long. What each of them means is set in "How this book is written" (gear), 10 to 2000 words, for all books; at first 30, 60 and 140. From 80 words on, the AI goes on with its turn until about that length is reached or it has nothing new to tell. From 35 to 79 words it goes on only when fewer than 60% of the words are there. An answer can be shorter or longer.
- "How this book is written" (gear) sets role play, co-writer or writing alone, the style, the length of the answers, the pace, the planned length, adult stories, sex scenes, the phrases to avoid, whether notes are taken, and who writes.
- "Pace" has fast, medium, slow and very slow. Fast: every answer moves the story on. Slow and very slow: more description, small steps, no jumps in time, and nothing is solved in passing. "By length" takes the pace from the planned length over all volumes: up to 120 pages fast, up to 380 medium, up to 1200 slow, above that very slow.
- "Planned length" is the number of pages, the volume and the number of volumes. A page counts as 280 words. The model is told on which page of the plan the book is. Without a planned length, the pace is medium.
- The model sees 16,384 tokens at a time, about 11,000 words with everything that is sent along. After every turn it writes down how things stand: who is where, clothes, wounds, what is open or in somebody's hands. This goes along with the next turn. Older text goes along as a summary.
- A long answer is written in several steps. Sentences that repeat earlier text or break a rule are left out, and further steps follow until about nine tenths of the wanted words are there.
- An answer begins a new paragraph when somebody else speaks or acts. In long answers in English, scenery that one of the last three answers told in nearly the same words is left out, and in a role play the same gestures too. Nothing is left out of intimate scenes in this way.
- "Sex scenes: Stay in the scene", on at first, works in books with adult stories on. A scene stays where you put it: while it is intimate, the model gets no storylines, plans and events, it is told not to end the scene and not to jump ahead, and sentences that do so are left out. The scene ends with your own text or a wish, for example "the next morning". The model is also told not to begin such a scene by itself. Nobody comes in, speaks or looks on who is not there, unless your own text or a wish brings them in. The program knows such a scene and its end by English words. "Follow the story" switches this off.
- "How they are told" sets how openly: hinted, like the text before, or with every detail. At first it is every detail. An answer that only hints at the scene or tells of something else is then asked for again.
- In a book with the genre "erotica", such scenes are the main matter: the model takes them up when the text gives a reason. In all other genres it waits for you.
- "Phrases to avoid" (gear, "Edit the list") is a list of worn-out phrases, for all books. At first it has 148. When an answer has one of them, the model is asked for another sentence in its place; if that fails twice, the sentence is left out, unless somebody speaks in it. One phrase stands on each line. Other forms of the words are found too: `trace` also finds "traced". `XX`, `YY` or `…` stand for up to five other words, `/` stands between words that mean the same: `XX finger/hand traces YY's spine/back`. A selected phrase on the page gets there with a right click, "Avoid this phrase". An empty list switches this off. Your own text is not changed.
- The program also finds what this book says too often: three words about a body or a feeling that stand in three of the last twelve answers, for example "eyes filled with", are written anew. A short sentence of the telling that stands in the last twelve answers is not told again. A word such as "softly" behind "she says" is left out when one of the last twelve answers had it there. With an empty list, the first of these is off.
- While the list is not empty, sentences that use the same words as an earlier answer in the chapter, for example "looks around the crowded kitchen", are asked for anew once, at most six in an answer. In co-writer mode, additions such as ", his voice low" are left out if one of the two answers before had such an addition.
- In a sex scene, every step gets two suggestions for something particular that could happen, taken at random from a built-in list. The model may leave them out.
- For somebody new, the model gets four names to choose from, taken at random from a built-in list.
- In co-writer mode, the model first looks for the place in your wish and in the title and the idea of the book: "A smith gets a strange order" begins in the smithy. If nothing there points to a place, one is drawn from a built-in list: places of today, of old times or of the future, depending on the genre, the wish and the pages of the world. An intimate first scene gets one from a list of private places. When the text of a book or a chapter is deleted, its last place is forgotten, and a new beginning gets a new one. A new chapter, and a wish such as "the next morning", get a place as a suggestion too. A wish with a place, for example "they meet in the barn", goes first.
- What the text says about the time of day, about a shop or a similar place being open or closed, and about nobody else being there is sent along with every answer until the text says something newer. This is found by English words. While the text says that nobody else is there, nobody comes in.
- A card that was made with "New character" and has no name of its own yet is left alone: it is not filled in and is not in the scene. A card that you made is filled in only after its name stands in the text.
- In an intimate scene, the age of everybody has to be known. For characters that the AI brought in, it is taken from the story and put on the card. For characters that you brought in, the program asks once.
- The newest answer has a coloured ground on the page until the next turn is sent.

"Who writes" in the same place chooses the model, see the next section. At first it is one that runs on this computer, and nothing that is written leaves the computer. Only "Check facts" sends something, the topics that are ticked there.

Two things are left out in every book: anyone under 18 in anything sexual, and anything sexual about real people.

## Who writes

"Who writes" opens from "How this book is written" (gear) and has two parts.

"On this computer" lists models that run here. They need the package `ollama` and one download of 4 to 8 GB, which the list offers. What they get does not leave the computer. While a game holds the graphics card, the answers wait.

"Programs with an account" lists Claude (`claude`), Grok (`grok`) and Gemini (`agy`, Antigravity). They write the answers with an account of their own, and what they get is sent to their company.

- A program has to be installed. "Get it" opens the page of its maker. "Check" starts the program once to see whether it is signed in and which models it has. "Sign in" opens its own sign-in in a terminal. zestquill asks for no key and no password and keeps none.
- "Choose" opens a page the first time that says what is sent, to whom, and that their rules and prices apply. Nothing is sent before it is confirmed there. The choice holds for all books. "Turn off" ends it. The model "In use" on the left writes the scenes that stay here.
- The answers of the story and of the side chat are written by the program. Everything else stays with the model on this computer: reading the text, taking notes, checking the answers, other sentences for worn-out phrases, titles, "Check against the book" and "Check facts". Without such a model, these things are not done.
- Intimate and gory scenes are never sent, in any book. The model on this computer writes them. This is decided before anything is sent, from your turn, your wish and the text before. If there is no model on this computer, such a scene is not written, and the panel says so.
- In place of such a scene, the program later gets one sentence, for example "They spend the night together." The model on this computer writes it. The lock below the last turn of the scene shows it, and it can be changed there. Without a sentence, "(A part of the story is not told here.)" is sent.
- If the program declines an answer, the model on this computer writes it, and the next three answers of the story too.
- In books with adult stories on, only English is sent, because such scenes are known by English words.
- "Keep this book on this computer" in "How this book is written" holds for one book: no such program is asked for it, and "Check facts" is off. "Stays on this computer" on a card or a page keeps this page back. A person who takes part in the scene is then sent with the name only. What the story itself tells is part of the text and is sent.
- What a model on this computer has answered in the side chat is not sent later.
- The line below the field says who writes the next answer and whether the text leaves the computer.

## Notes from the text

The program fills the cards and the pages from the text of the book, no matter if you wrote it alone, with the co-writer or in a role play:

- Characters: a card for everyone with a name who takes part, the relationships, and under "What the story did" what a scene changed for them.
- World: places with "Where it is" (a room, the house, the town), history, rules, magic, peoples and groups, languages and things.
- Events, story lines, and the genre if none is chosen.

The local model reads the new text after each turn. It reads text that you write yourself, and text that was in the book before, after nothing was typed for 20 seconds. Each passage is read twice, once for the people and once for the world. "Take notes: Off" in "How this book is written" stops this. Without a model, nothing is read.

- All of it can be edited, and you can add entries of your own. What you wrote on a card or a page is never changed. New facts stand below it as a list with the chapter they come from.
- The x beside such a fact takes it out, and it is not noted again.
- A character or a page that is named in the text cannot be deleted. It can be renamed and changed.
- A fact belongs to the passage it comes from. If the passage is taken out, the fact goes too. Earlier in the book, the model is not told of it.
- "Married" is only noted if the text says so.
- An event is noted once, also if the story tells of it again. Of the open questions that the program notes, the newest five of a chapter stay open. Those that you write yourself stay until you close them.
- A person of whom the notes say plainly that they are dead is named to the model as dead, and the program does not let them speak. If the text lets them speak again by name later in the book, or the notes say that they are alive, they count as alive.
- Notes can be wrong or miss something, since a small model makes them.

## Import lore

"Import lore" at the top of the lists Characters, World, Events, Story lines and Idea reads a text about the world of the book and makes pages of it. "From a lore text" on the start page, or "A text about its world" in the window for a new book, begins a book with it.

- The text is pasted or chosen as files, also several at once: TXT, Markdown, HTML, DOCX and ODT. PDF cannot be read.
- "Read it" gives the text to the local model in parts of about 420 words. Headings, lists and tables are read without the model. The page shows the part, the time that is left and how much was found. "Stop" and "Go on" work at any time, also after the program was closed. The page can be closed while it reads. "Import lore" is coloured while a text is read or waits to be looked through.
- The role play, the notes and the side chat go first. Reading waits until the model had nothing else to do for 45 seconds, and while a game runs.
- Mistral Nemo reads the text if it is on this computer, also if another model writes. In tests it got 35 of 36 entries of tidy notes, 37 of 49 of a text in loose prose, and 17 of 24 of the notes of a talk. What it missed can be made by hand from "Not sorted in".
- A paragraph that tells what happens in the book ("How it goes: ...", "Then ...", "On the last morning ...") becomes points of the storyline, one for each sentence, in the order of the text. Without such words it is not recognised. Scenes with speech in them are not taken apart.
- Greeting and signature of a letter are left out.
- "Only headings and lists" needs no model. It finds what has a heading of its own or stands in a list, and little in running text.

What was found is listed by kind: characters, places, peoples and groups, magic systems, things, rules, history, languages, story lines, points of the storyline, open questions, ideas, genre and idea of the book. Nothing is in the book until "Take over" is pressed.

- Every field has the sentences of the text it was made from. What has no such sentence is left out.
- Entries and fields have a tick. Text, name and kind can be changed. "Is the same as" joins two entries.
- If the text says two things about the same matter, both are shown. One of them is chosen, or it becomes an open question in the book.
- "Adds to" means that the book has such a card or page. Only its empty fields are filled. Where both have something, the text of the book stays unless "Add this to it" or "Take this instead" is pressed.
- "Not sorted in" lists the paragraphs that led to no entry, and in the other paragraphs the sentences of five words or more that no entry was made from. Sentences that follow each other are one line. Each can become an entry or be added to one. A sentence of which an entry took only a small part is listed too.

"Take over" is one step for undo. Chapters are not changed. The whole text is kept as a page in Notes, under Research. Cards, pages and points show under "From the lore text" the sentences they were made from.

## Side chat

The tab "Side chat" of the panel answers questions about the story: who knows what, what happened where, what could come next. Nothing of it gets into the book or into the role play. Ctrl+Shift+Space changes between the two tabs. In a book that is written alone, the panel has only the side chat.

- A book can have several side chats. The first question makes one. The buttons beside the list make a new one, rename it and delete it. A deleted chat comes back with undo.
- "As of" sets how far the answers know the book: up to the end of the chapter where you are, of another chapter, or the whole book. With a chapter, nothing that comes later is given to the model.
- Up to 3000 words, the model gets the whole text up to that place. Of a longer text it gets the beginning, the last 300 words and up to 900 words of the passages that fit to the question. If you ask for a line of the text and the answer quotes one that does not stand there, the question is asked once more.
- From a scratch pad, a question is asked as of the place of the pad: the answers know the book up to the paragraph where the pad stands, and the text of the pad as a draft that has not happened yet. Of a pad with more than 500 words, the last 500 are given.
- "Ask about this" in the menu of selected text, on the page and on a pad, quotes it into the field. Of a longer selection, the first 400 words are quoted.
- An answer names the chapter or scene where something stands. The buttons below it go there.
- Questions and answers can be corrected and taken out, and an answer can be written again. Every version stays.
- "Keep in the notes" reads an answer, or the part of it that is selected, and proposes entries for the characters, the world, the events and the story lines. What is ticked is kept. "Put on the page" writes it at the cursor in the text, or "Put on the pad" at the cursor of the pad.
- While the role play waits for an answer, a question waits until it is written, and the other way round.

## Export

The section "Export" (Ctrl+P) shows the pages of the book beside the settings and writes a file.

| Format | |
| --- | --- |
| E-book (EPUB) | EPUB 3, for e-readers, Kindle and online shops |
| Printed book (PDF) | Inside of a paperback: 5 sizes or an own one, mirrored margins, page numbers, chapters on right pages |
| PDF for the screen | With cover and links |
| Manuscript (PDF, Word) | Standard form for publishers |
| Word (DOCX), LibreOffice (ODT) | Text with styles |
| Web page (HTML), Markdown, plain text | |

- "Part of the book" exports from one chapter to another. This choice is not kept.
- The other settings are kept in the project and can be undone. Settings that a format does not use are grey.
- "Front and back" sets subtitle, author, language, series, publisher, year, ISBN, the page with the copyright, dedication, epigraph, the page about the author and the cover. The language sets the words "Chapter" and "Contents" and the hyphenation.
- A cover is a JPEG or PNG picture of at most 10000 x 10000 pixels and 50 MB. It is copied into the project.
- Chapters that are "Not part of the book" are left out.
- The pages shown for an e-book, Word, LibreOffice and a web page are an example. The program that opens the file makes its own.

## Keys

| Key | |
| --- | --- |
| Enter | New paragraph |
| Shift+Enter | New line in the same paragraph |
| Ctrl+Enter | Scene break |
| Ctrl+E, Ctrl+B | Italics, bold |
| Ctrl+I | Italics if text is selected, otherwise keep an idea |
| Ctrl+Z, Ctrl+Y | Undo, redo; the page goes to the place that changed |
| Ctrl+A | Select the chapter, a second time the whole book |
| Ctrl+K | Find chapters, text, characters, pages, points and ideas |
| Ctrl+F | Find and replace in the text |
| F3, Shift+F3 | Next hit, the one before |
| Ctrl+Shift+N | New chapter at the end |
| Ctrl+N, Ctrl+O | New book, list of books |
| Ctrl+S | Save now |
| Ctrl+P | Export |
| Ctrl++, Ctrl+-, Ctrl+0 | Size of the page |
| F4, Shift+F4 | Next word that is not known, the one before |
| F7 | Scratch pad, and back to the page |
| F8 | Role play and side chat. If the panel has a window of its own: the other window. In the window of a pad: the side chat beside it |
| Ctrl+Shift+Space | Change between story and side chat |
| F9, F10, F11 | List, card, only the page |
| Escape | Close what is open |
| Ctrl+W | Close this window |
| Ctrl+Q | Close all windows of the book |

## Files

| Place | |
| --- | --- |
| `~/Documents/zestquill/TITLE/` | A book. The folder for new books can be changed in the settings. |
| `~/.config/zestquill/settings.toml` | Settings |
| `~/.local/share/zestquill/books.json` | Books in other folders |
| `~/.local/share/zestquill/words.txt` | Known words of all books, one in each line |

Folder of a book:

| File | |
| --- | --- |
| `TITLE.quill` | Project file: title, author, genre, order of the chapters |
| `chapters/` | One Markdown file for each chapter |
| `characters/`, `world/` | One file for each character and each page |
| `events/`, `lines/`, `notes/`, `chats/` | Further pages and the history of the text |
| `pads/` | One file for each scratch pad |
| `timeline.json` | Branches of the storylines, written when there are some |
| `export.json` | Settings of the export |
| `asked.json` | The place each question of a side chat was asked about, written when there are some |
| `taken.json` | The passages that scratch pads were taken from, written when there are some |
| `checked.json` | What is "not a mistake" in this book, written when there is some |
| `spelling.json` | Known words of this book and the places that are ignored, written when there are some |
| `import/lore.json` | The lore text that is being read and what was found in it. "Throw away", pressed twice, and "Another text" delete it. After "Throw away" the text stands in the field again until the book is closed |
| `notes/sources.json` | The sentences of a lore text that cards, pages and points were made from, written when there are some |
| `pictures/` | The cover |
| `versions/` | Earlier versions as zip files |
| `versions/aside/` | Files that were replaced after another program had changed them |
| `cache/` | Can be deleted while the book is closed |

The head of a file stands between two lines with `+++`. Fields that this version does not know stay in the file.

In a chapter `*word*` is italics, `**word**` is bold and `***` on its own line is a scene break. An empty line starts a new paragraph.

## Saving

- A change is written about one second after it, when the window loses the focus, and when it is closed.
- A file is written under another name first and then put in the place of the old one. If several files change together, the whole state is written before them, and an interrupted save is finished when the book is opened again.
- One version of every day is kept, and one before larger deletions, before replacing everywhere and before joining chapters. "Earlier versions of this book" in the list of books brings one back. Pads, side chats, own words of the dictionary and the text in the entry stay as they are then.
- If another program has changed a file, zestquill asks which version is kept. The other one goes to `versions/aside/`.
- "Pack into one file" in the menu of a book writes a zip file with everything that belongs to it.

## Look of the page

"Book" shows the text as in a printed book. "Manuscript" shows it as publishers ask for it: Courier, 12 pt, double spaced, margins of one inch, `#` for a scene break. This follows the [manuscript format of William Shunn](https://www.shunn.net/format/classic/).

## Limits

- On Wayland, a program cannot place its windows or bring them to the front. Windows come back with their size and not with their place, and F8 only marks the other window in the task bar if the desktop does that.
- What you write on a card holds for the whole book. A question as of an early chapter gets the whole card, even if a part of it happens later. Events and points of the storyline are only given from their chapter on. If they have no chapter, they are only given at the end of the book.
- A question from a scratch pad gets the events of the chapter in which the pad stands, even if they happen after its place in the chapter.
- A scene that is put into an earlier chapter does not change the chapters behind it, even if they no longer fit.
- The place of the role play is not kept when the book is closed. It starts at the end of the chapter again.
- Intimate and gory scenes are known by lists of English words. A scene that has none of these words can be sent, and a harmless one that has them stays here.
- An answer can still move your character if it calls it something that is not on the card, such as "the woman", or if more than two people talk and a line names nobody.
- The answers of the model can be wrong. The place that an answer names shows what stands in the book.
- Only the spelling of English words is checked, not the grammar. A wrong word that exists, such as "form" for "from", is not found. Names, ages and the entries that are offered for the cards are not checked.
- "Check against the book" can miss things and can list things that are right. It compares with the pages and the notes from the text, not with every sentence of the earlier chapters. What stands in the fields of a card counts for the whole book.
- "Check facts" finds only what an article with a fitting title says. The model names only some of the statements in a text and can read an article in a wrong way. "Agrees" is no proof, and an article can be wrong.
- A lore text can have about 300,000 words, a file up to 64 MB. The headings, kinds and cue words that the import knows are English. In another language it depends on the model alone and finds less.
- The import can miss entries, give a sentence to the wrong character, or list one character twice under two names. "Not sorted in" shows what was missed.
- After taking over a very long text, saving can take some seconds, since every page is a file.
- No pictures in the text and no comments yet.
- The export has no covers with a back and a spine for printing.
- The page is not divided into sheets of paper.
- A chapter file can have up to 16 MB, a book up to 12 000 files.
- Linux with Wayland or X11.

## Release

`just release [VERSION]` runs the checks and tests, sets the version, tags it, and publishes it on GitHub and in the AUR. Without a version it takes the next free one. `just release --dry-run` only shows the version.

## Licence

MIT, see `LICENSE`. The licences of the fonts, the symbols, the page layout and the list of English words are in `licences`.
