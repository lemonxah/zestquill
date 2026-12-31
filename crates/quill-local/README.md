# quill-local

Asks the writing partner: one on this computer through an own `ollama`, or a hosted one through a program that the writer has signed in to (`src/accounts.rs`). It has no window. What stands in a question is made by `quill-mate`.

## Ask

```rust
let places = Places::new(&data_folder);
let desk = Desk::start(places, ring);
desk.ask(&who, &question, &book, is_local)?;
for (number, news) in desk.take() {
    match news {
        News::Piece(text) => {}
        News::End(whole_text) => {}
        News::Waits(game) => {}
        News::Declined => {}
        News::Failed(words) => {}
    }
}
desk.stop(question.number);
```

- `ring` is called from another thread whenever `take` has something new.
- `Who` is `Own { mind }` or `Hosted { partner, model }`. It can be kept in a settings file.
- Several questions can run at the same time. A question with the number of a running one replaces it.
- After `News::Waits` the pieces up to now are void. The question starts again by itself when the game has ended.
- After `News::End`, `Declined` or `Failed` nothing more comes for this number. After `stop` nothing new is asked for, but pieces that were already told can still be in `take`.
- A program that says nothing for three minutes is ended.

## A book that stays on this computer

A hosted program is only started with a `Pass`. Only `src/wall.rs` can make one, and it makes none for a book with `is_private` or for a question that is for a local model only. `ask`, `Accounts::look` and `Accounts::sign_in` return an error then. `Desk::keep_to` ends the hosted answers that still run when a book becomes private.

## Models on this computer

- `Shelf` shows, downloads and deletes the models. They lie in the folder `mind` of the own data folder.
- Models that zestmate has in its folder are `State::Lent`: they are used through links and never written, moved or deleted.
- The own `ollama serve` listens on a free port of 127.0.0.1, knows only the own folder and ends after ten minutes without a question, with the desk, and when the program is gone. An `ollama` of the user is not touched.
- While a game runs, the server is ended and questions wait. `Desk::wait_for_games(false)` turns this off.
- A game is a program from `steamapps/common`, a Windows program that is no known launcher or helper, or a program started by Steam, Lutris or Heroic outside the system folders. The check runs every two seconds and only while a local model is in use.

## Hosted programs

They run in an empty folder of the own data folder, without tools, web search, own settings and stored sessions. Variables with keys are taken out of their environment, so that they use the account that is signed in. `Accounts` tells who is signed in and which models there are, and opens the sign-in in a terminal.

## Needs

`ollama` for local models, `curl` for downloads, `setpriv` (util-linux) to end the server together with the program.
