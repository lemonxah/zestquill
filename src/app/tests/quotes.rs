use super::play::own;
use super::*;
use crate::play::Message as Own;
use quill_book::Quotes;
use quill_book::pages::Place;

const HERS: &str = "\"It's late,\" says Jem.";
const CURLY: &str = "\u{201c}It\u{2019}s late,\u{201d} says Jem.";

impl Rig {
    fn types(&mut self, text: &str) {
        for letter in text.chars() {
            self.act(Act::Put(letter.into()));
        }
    }

    fn ends(&self, text: &str) -> bool {
        let last = self.book().pieces.last();
        last.is_some_and(|piece| piece.text.ends_with(text))
    }
}

#[test]
fn quotes_follow_the_book_or_the_choice_in_the_settings() {
    let mut rig = Rig::new();
    rig.make("Letters");
    rig.types(HERS);
    assert_eq!(rig.text(0).trim(), CURLY);
    rig.follow(Command::Undo);
    rig.follow(Command::Redo);
    assert_eq!(rig.text(0).trim(), CURLY);
    rig.follow(Command::Quotes(Quotes::Straight));
    rig.types(&format!(" {HERS}"));
    assert_eq!(rig.text(0).trim(), format!("{CURLY} {HERS}"));
    rig.follow(Command::Quotes(Quotes::Book));
    rig.write(&format!(" {HERS}"));
    let text = format!("{CURLY} {HERS} {HERS}");
    assert_eq!(rig.text(0).trim(), text);
    rig.types(&format!(" {HERS}"));
    assert_eq!(rig.text(0).trim(), format!("{text} {HERS}"));
    let mut rig = rig.again();
    assert_eq!(rig.app.settings.quotes, Quotes::Book);
    rig.follow(Command::Quotes(Quotes::Curly));
    let rig = rig.again();
    assert_eq!(rig.app.settings.quotes, Quotes::Curly);
}

#[test]
fn quotes_stay_as_typed_in_a_book_that_is_not_english() {
    let mut rig = Rig::new();
    rig.make("Briefe");
    rig.project()
        .change_things(|book| book.language = "de".into());
    rig.types(HERS);
    assert_eq!(rig.text(0).trim(), HERS);
}

#[test]
fn turns_and_answers_get_the_same_quotes() {
    let mut rig = Rig::at_play();
    rig.follow(Command::Quotes(Quotes::Curly));
    rig.answer("Mara nods. \"Then don't stay,\" she says.");
    assert!(rig.ends("\u{201c}Then don\u{2019}t stay,\u{201d} she says."));
    rig.follow(Command::Quotes(Quotes::Straight));
    rig.say(HERS);
    assert!(rig.ends(HERS));
    rig.answer("\u{201c}Then go,\u{201d} says Mara and turns the lamp down a little.");
    assert!(rig.ends("\"Then go,\" says Mara and turns the lamp down a little."));
    let (id, _) = rig.book().last_here().unwrap();
    rig.follow(Command::Quotes(Quotes::Curly));
    let before = rig.text(0);
    rig.tell(own(Own::Edit(id)));
    rig.tell(own(Own::Keep));
    assert_eq!(rig.text(0), before);
}

#[test]
fn undo_goes_to_the_place_of_the_change() {
    let mut rig = Rig::new();
    rig.make("Places");
    rig.write("One two three.\n\nFour five six.");
    rig.follow(Command::NewChapter);
    rig.write("Seven eight.");
    rig.project()
        .page
        .select(Place { sheet: 0, at: 6 }, Place { sheet: 0, at: 10 });
    let from = rig.project().page.from;
    let word = rig.project().page.selected();
    rig.act(Act::Erase(Step::Left));
    rig.project().page.go(Place { sheet: 1, at: 99 });
    rig.follow(Command::Undo);
    let page = &rig.project().page;
    let wanted = Place {
        at: from.at + word.len(),
        ..from
    };
    assert_eq!((page.from, page.at), (wanted, wanted));
    rig.follow(Command::Redo);
    assert_eq!(rig.project().page.at, from);
}
