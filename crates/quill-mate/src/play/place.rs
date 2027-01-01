use super::{Play, Work};
use quill_book::Book;

impl Play {
    pub fn is_here(&self) -> bool {
        match &self.now {
            Some(work) => !matches!(work, Work::Talk | Work::Keep | Work::Again(_)),
            None => {
                let is_asked = self.soon.is_some() || self.start.is_some() || self.round.is_some();
                is_asked || self.again.is_none() && !self.is_talking()
            }
        }
    }

    pub(super) fn ahead(&self) -> String {
        let known = self.ahead.clone().or_else(|| self.book.follows());
        known.filter(|_| self.is_leading).unwrap_or_default()
    }

    pub(super) fn ahead_of(&self, id: u32) -> Option<String> {
        if !self.book.is_inside() || self.book.last_here() != Some((id, 0)) {
            return None;
        }
        let mut book: Book = self.book.clone();
        book.hold();
        book.follows()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ask::{Job, Question};
    use crate::play::Way;
    use quill_book::book::By;
    use quill_book::chance::Chance;
    use quill_book::chats::Desk;
    use quill_book::samples::{LATER, long};

    const NEXT: &str = "Mara puts it behind the clock.";
    const HERS: &str =
        "Jem holds the letter up to the lamp. \"Who sends a letter without a name?\"";
    const ANSWER: &str = "\"Somebody who does not want it back,\" Mara says and dries her hands.";

    fn set() -> (Play, Book, u32) {
        let mut book = long();
        let chapter = book.chapters[1].id;
        let at = book.text(chapter).find(NEXT).unwrap();
        let pin = book.pin(chapter, at, false).unwrap();
        assert!(book.play_at(&pin, None) && book.is_inside());
        let way = Way {
            lengths: crate::Lengths::new([30; 3]),
            ..Way::default()
        };
        let play = Play::new(book.clone(), way, Chance::from(2));
        (play, book, chapter)
    }

    fn lend<T>(play: &mut Play, book: &mut Book, work: impl FnOnce(&mut Play) -> T) -> T {
        play.book = book.clone();
        if play.is_here() {
            play.book.hold();
        }
        let told = work(play);
        play.book.release();
        play.take_change();
        *book = play.book.clone();
        told
    }

    fn asked(play: &mut Play, book: &mut Book) -> Question {
        lend(play, book, Play::ask).unwrap()
    }

    fn all(question: &Question) -> String {
        let turns = question.turns.iter().map(|(_, text)| text.as_str());
        let turns: String = turns.collect::<Vec<_>>().join("\n");
        [&question.system, &turns, &question.words]
            .map(String::as_str)
            .join("\n")
    }

    #[test]
    fn a_turn_in_the_middle_is_answered_in_the_middle() {
        let (mut play, mut book, chapter) = set();
        let old = book.text(chapter);
        let others: Vec<String> = book.chapters.iter().map(|own| book.text(own.id)).collect();
        let turns = [
            (HERS, ANSWER),
            (
                "Jem turns the paper over. The back is empty.",
                "\"Read it or burn it,\" says Mara. \"The lamp is not free.\"",
            ),
            (
                "Jem gives the letter to Mara.",
                "Mara weighs it in her hand and looks along the shelf.",
            ),
        ];
        for (hers, answer) in turns {
            assert!(lend(&mut play, &mut book, |play| play.write(hers)));
            let mut question = asked(&mut play, &mut book);
            while question.job == Job::Read {
                lend(&mut play, &mut book, |play| {
                    play.answer(question.number, "{}")
                });
                question = asked(&mut play, &mut book);
            }
            assert_eq!(question.job, Job::Tell);
            let told = all(&question);
            assert_eq!(told.matches(NEXT).count(), 1, "{told}");
            assert!(question.words.contains("Lead up to it") && question.words.contains(hers));
            assert!(!LATER.iter().any(|(_, words)| told.contains(words)));
            lend(&mut play, &mut book, |play| {
                play.answer(question.number, answer)
            });
            assert!(book.text(chapter).contains(answer), "{:?}", play.trouble);
        }
        let new = turns.map(|(hers, answer)| format!("{hers}\n\n{answer}"));
        let new = new.join("\n\n");
        assert_eq!(
            book.text(chapter),
            old.replace(NEXT, &format!("{new}\n\n{NEXT}"))
        );
        for (own, known) in book
            .chapters
            .iter()
            .zip(others)
            .filter(|(own, _)| own.id != chapter)
        {
            assert_eq!(book.text(own.id), known);
        }
    }

    #[test]
    fn what_follows_is_only_told_when_it_is_wanted() {
        let (mut play, mut book, _) = set();
        play.is_leading = false;
        lend(&mut play, &mut book, |play| play.write(HERS));
        let question = asked(&mut play, &mut book);
        assert!(!all(&question).contains(NEXT));
    }

    #[test]
    fn an_answer_that_tells_what_follows_is_written_again() {
        let (mut play, mut book, chapter) = set();
        lend(&mut play, &mut book, |play| play.write(HERS));
        let question = asked(&mut play, &mut book);
        let text = format!("\"Nobody,\" she says. {NEXT}");
        lend(&mut play, &mut book, |play| {
            play.answer(question.number, &text)
        });
        assert_eq!(book.text(chapter).matches(NEXT).count(), 1);
        assert!(!book.text(chapter).contains("Nobody,") || !play.is_writing());
    }

    #[test]
    fn another_version_in_the_middle_leads_up_to_the_same_text() {
        let (mut play, mut book, chapter) = set();
        lend(&mut play, &mut book, |play| play.write(HERS));
        let question = asked(&mut play, &mut book);
        lend(&mut play, &mut book, |play| {
            play.answer(question.number, ANSWER)
        });
        let (id, _) = book.last_here().unwrap();
        assert!(lend(&mut play, &mut book, |play| play.run_again(
            Desk::Story,
            &[id],
            ""
        )));
        assert!(!play.is_here());
        let question = asked(&mut play, &mut book);
        assert_eq!(all(&question).matches(NEXT).count(), 1);
        let new = "\"The post,\" says Mara. \"I only carry soup.\"";
        lend(&mut play, &mut book, |play| {
            play.answer(question.number, new)
        });
        let piece = book.pieces.iter().find(|piece| piece.id == id).unwrap();
        assert_eq!(
            (piece.by, piece.text.as_str(), piece.takes.len()),
            (By::Mate, new, 2)
        );
        assert!(book.text(chapter).contains(&format!("{new}\n\n{NEXT}")));
        lend(&mut play, &mut book, |play| play.choose(Desk::Story, id, 0));
        assert!(book.text(chapter).contains(&format!("{ANSWER}\n\n{NEXT}")));
    }

    #[test]
    fn a_question_in_the_side_chat_knows_the_whole_book_meanwhile() {
        let (mut play, mut book, _) = set();
        let chat = book.new_chat("Tobin");
        lend(&mut play, &mut book, |play| {
            play.book.release();
            play.talk(chat, "What happens to Tobin?", 0)
        });
        assert!(!play.is_here());
        let question = asked(&mut play, &mut book);
        assert_eq!(question.job, Job::Talk);
        let told = all(&question);
        assert!(told.contains("Tobin is dead"), "{told}");
    }

    #[test]
    fn everything_that_was_put_in_is_read_and_the_reading_comes_to_an_end() {
        let (mut play, mut book, chapter) = set();
        lend(&mut play, &mut book, |play| play.write(HERS));
        let mut jobs = 0;
        while let Some(question) = lend(&mut play, &mut book, Play::ask) {
            let text = match question.job {
                Job::Tell => ANSWER,
                Job::Read => {
                    "{\"happened\": \"Jem asks about the letter.\", \"here\": [\"Jem\", \"Mara\"]}"
                }
                _ => "{}",
            };
            lend(&mut play, &mut book, |play| {
                play.answer(question.number, text)
            });
            jobs += 1;
            assert!(jobs < 60, "{:?}", question.job);
        }
        let own = &book.pieces[book.range(chapter)];
        let new: Vec<_> = own
            .iter()
            .filter(|piece| [HERS, ANSWER].contains(&piece.text.as_str()))
            .collect();
        assert!(new.len() == 2 && new.iter().all(|piece| piece.is_read));
    }
}
