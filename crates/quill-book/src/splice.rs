use crate::book::{Book, By, Piece};
use crate::words::count;
use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;

const GAP: &str = "\n\n";
const LONG: usize = 3600;
const PART: usize = 1800;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    pub from: usize,
    pub until: usize,
    pub new: Range<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    First,
    Last,
    New,
}

struct Seen {
    place: usize,
    start: usize,
    end: usize,
}

pub fn difference(old: &str, new: &str) -> Option<Cut> {
    if old == new {
        return None;
    }
    let alike = old.char_indices().zip(new.chars());
    let from = alike
        .take_while(|((_, one), two)| one == two)
        .last()
        .map_or(0, |((at, letter), _)| at + letter.len_utf8());
    let ends = old[from..].chars().rev().zip(new[from..].chars().rev());
    let end: usize = ends
        .take_while(|(one, two)| one == two)
        .map(|(letter, _)| letter.len_utf8())
        .sum();
    Some(Cut {
        from,
        until: old.len() - end,
        new: from..new.len() - end,
    })
}

fn cuts(old: &str, new: &str) -> Vec<Cut> {
    let (mut from, mut start) = (0, 0);
    let (mut before, mut after) = (old.split(GAP), new.split(GAP));
    let mut cuts = Vec::new();
    loop {
        match (before.next(), after.next()) {
            (Some(one), Some(two)) => {
                cuts.extend(difference(one, two).map(|cut| Cut {
                    from: from + cut.from,
                    until: from + cut.until,
                    new: start + cut.new.start..start + cut.new.end,
                }));
                from += one.len() + GAP.len();
                start += two.len() + GAP.len();
            }
            (None, None) if cuts.len() > 1 => return cuts,
            _ => return difference(old, new).into_iter().collect(),
        }
    }
}

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

fn has_break(before: &str, after: &str) -> bool {
    let end = &before[before.trim_end().len()..];
    let start = &after[..after.len() - after.trim_start().len()];
    end.contains('\n') || start.contains('\n')
}

fn shares(head: &str, middle: &str, rest: &str, is_one: bool) -> Vec<(Range<usize>, Origin)> {
    use Origin::{First, Last, New};
    let (one, two) = (head.len(), head.len() + middle.len());
    let end = two + rest.len();
    let is_new = !is_blank(middle);
    let is_after = is_new && has_break(head, middle);
    let is_before = is_new && has_break(middle, rest);
    let last = if is_one { First } else { Last };
    match (is_blank(head), is_blank(rest)) {
        (false, false) if is_one => vec![(0..end, First)],
        (false, false) if !is_after => vec![(0..two, First), (two..end, Last)],
        (false, false) if !is_before => vec![(0..one, First), (one..end, Last)],
        (false, false) => vec![(0..one, First), (one..two, New), (two..end, Last)],
        (false, true) if is_after => vec![(0..one, First), (one..end, New)],
        (false, true) => vec![(0..end, First)],
        (true, false) if is_before => vec![(0..two, New), (two..end, last)],
        (true, false) => vec![(0..end, last)],
        (true, true) if is_new && is_one => vec![(0..end, First)],
        (true, true) if is_new => vec![(0..end, New)],
        (true, true) => Vec::new(),
    }
}

pub fn parts(text: &str) -> Vec<Range<usize>> {
    if text.len() <= LONG {
        return std::iter::once(0..text.len()).collect();
    }
    let mut parts = Vec::new();
    let mut from = 0;
    for (at, _) in text.match_indices('\n') {
        if at - from >= PART && !is_blank(&text[from..at]) && !is_blank(&text[at..]) {
            parts.push(from..at);
            from = at;
        }
    }
    parts.push(from..text.len());
    parts
}

impl Book {
    fn seen(&self, chapter: u32) -> Vec<Seen> {
        let mut start = 0;
        let shown = self.range(chapter);
        let shown = shown.filter(|place| !self.pieces[*place].is_out);
        shown
            .map(|place| {
                let piece = &self.pieces[place];
                let end = start + piece.gap.len() + piece.text.len();
                let from = std::mem::replace(&mut start, end);
                Seen {
                    place,
                    start: from,
                    end,
                }
            })
            .collect()
    }

    fn beside(&self, place: usize) -> Vec<String> {
        let before = place
            .checked_sub(1)
            .and_then(|place| self.pieces.get(place));
        match before {
            Some(piece) if place < self.pieces.len() => piece.here.clone(),
            _ => self.stage.here().map(|card| card.name.clone()).collect(),
        }
    }

    pub fn lost(&self, chapter: u32, cut: &Cut) -> usize {
        count(self.text(chapter).get(cut.from..cut.until).unwrap_or(""))
    }

    pub fn rewrite(&mut self, chapter: u32, new: &str) -> bool {
        if self.chapter(chapter).is_none() {
            return false;
        }
        let mut old = self.text(chapter);
        let cuts = cuts(&old, new);
        for cut in cuts.iter().rev() {
            let middle = &new[cut.new.clone()];
            let next = [&old[..cut.from], middle, &old[cut.until..]].concat();
            let cut = Cut {
                new: cut.from..cut.from + middle.len(),
                ..*cut
            };
            self.rewrite_at(chapter, &old, &next, cut);
            old = next;
        }
        !cuts.is_empty()
    }

    fn rewrite_at(&mut self, chapter: u32, old: &str, new: &str, cut: Cut) {
        self.carry_remarks(chapter, cut.from, cut.until, cut.new.len());
        self.carry_pads(chapter, old, new, &cut);
        let seen = self.seen(chapter);
        let last = seen.len().saturating_sub(1);
        let at = |point: usize| {
            let place = seen.iter().position(|seen| seen.end >= point);
            place.unwrap_or(last)
        };
        let final_one = at(cut.until);
        let first = at(cut.from);
        let gap = seen.get(first).map_or("", |own| &old[own.start..cut.from]);
        let is_beside = !gap.is_empty() && is_blank(gap) && !gap.contains('\n');
        let first = first - usize::from(is_beside && first > 0);
        let has_tail = final_one >= last;
        let start = seen.get(first).map_or(0, |seen| seen.start);
        let end = seen.get(final_one).filter(|_| !has_tail);
        let end = end.map_or(old.len(), |seen| seen.end);
        let (head, rest) = (&old[start..cut.from], &old[cut.until..end]);
        let middle = &new[cut.new];
        let whole = [head, middle, rest].concat();
        let shares = if seen.is_empty() && !is_blank(&whole) {
            std::iter::once((0..whole.len(), Origin::New)).collect()
        } else {
            shares(head, middle, rest, first == final_one)
        };
        let places = match (seen.get(first), seen.get(final_one)) {
            (Some(first), Some(last)) => first.place..last.place + 1,
            _ => self.range(chapter).end..self.range(chapter).end,
        };
        let (made, carried) = self.made(chapter, places.clone(), &whole, &shares);
        if has_tail {
            if let Some(chapter) = self.chapter_mut(chapter) {
                chapter.tail = carried;
            }
        } else if let Some(next) = seen.get(final_one + 1)
            && !carried.is_empty()
            && let Some(piece) = self.piece_mut(next.place)
        {
            piece.gap.insert_str(0, &carried);
        }
        self.put(chapter, places, made);
    }

    fn made(
        &mut self,
        chapter: u32,
        places: Range<usize>,
        whole: &str,
        shares: &[(Range<usize>, Origin)],
    ) -> (Vec<Arc<Piece>>, String) {
        let old: Vec<Arc<Piece>> = self.pieces[places.clone()].to_vec();
        let here = self.beside(places.start);
        let mut made: Vec<Arc<Piece>> = Vec::new();
        let mut carried = String::new();
        for (range, origin) in shares {
            let known = match origin {
                Origin::First => old.first(),
                Origin::Last => old.last(),
                Origin::New => None,
            };
            let share = &whole[range.clone()];
            for (count, part) in parts(share).into_iter().enumerate() {
                let part = &share[part];
                let text = part.trim();
                let space = &part[..part.len() - part.trim_start().len()];
                let gap = format!("{}{space}", std::mem::take(&mut carried));
                let mut piece = match known {
                    Some(known) if count == 0 => known.clone(),
                    _ => Arc::new(Piece {
                        id: self.next_id(),
                        chapter,
                        by: known.map_or(By::Writer, |known| known.by),
                        here: known.map_or(&here, |known| &known.here).clone(),
                        ..Piece::default()
                    }),
                };
                if piece.gap != gap || piece.text != text {
                    let piece = Arc::make_mut(&mut piece);
                    piece.gap = gap;
                    if piece.text != text {
                        piece.change(text.to_owned());
                    }
                }
                part[part.trim_end().len()..].clone_into(&mut carried);
                made.push(piece);
            }
        }
        if shares.is_empty() {
            whole.clone_into(&mut carried);
        }
        let hidden = old.iter().filter(|piece| piece.is_out).cloned();
        let hidden: Vec<Arc<Piece>> = hidden.collect();
        let place = made.len().min(1);
        made.splice(place..place, hidden);
        (made, carried)
    }

    fn put(&mut self, chapter: u32, places: Range<usize>, made: Vec<Arc<Piece>>) {
        let is_end = places.end == self.pieces.len();
        let old: Vec<Arc<Piece>> = self.pieces.splice(places.clone(), made.clone()).collect();
        let pairs = old.iter().zip(&made);
        let same = pairs.take_while(|(one, two)| one.id == two.id && one.text == two.text);
        let changed = places.start + same.count();
        let start = self.range(chapter).start;
        self.cut_sums(chapter, changed.saturating_sub(start));
        let kept: BTreeSet<u32> = made.iter().map(|piece| piece.id).collect();
        let gone = old.into_iter().filter(|piece| !kept.contains(&piece.id));
        let gone: Vec<Arc<Piece>> = gone.collect();
        if gone.is_empty() {
            return;
        }
        if is_end {
            self.go_back(&gone);
        } else {
            let gone: BTreeSet<u32> = gone.iter().map(|piece| piece.id).collect();
            self.kept.retain(|(id, _)| !gone.contains(id));
            self.forget(&gone);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chance::Chance;
    use crate::samples::book;

    fn told() -> Book {
        let mut book = book();
        book.add(By::Writer, "Jem opens the door.", Vec::new());
        book.add(By::Mate, "Mara looks up. \u{201e}You?\u{201c}", Vec::new());
        book.add(By::Writer, "\"Me,\" she says.", Vec::new());
        for place in 0..3 {
            book.piece_mut(place).unwrap().is_read = true;
        }
        book
    }

    fn all(book: &Book) -> Vec<(By, &str, bool)> {
        let pieces = book.pieces.iter();
        let row = |piece: &Arc<Piece>| (piece.by, piece.is_read);
        pieces
            .map(|piece| (row(piece).0, piece.text.as_str(), row(piece).1))
            .collect()
    }

    fn change(book: &mut Book, old: &str, new: &str) {
        let text = book.text(book.now);
        assert!(text.contains(old), "{text}");
        let text = text.replacen(old, new, 1);
        assert!(book.rewrite(book.now, &text));
        assert_eq!(book.text(book.now), text);
    }

    #[test]
    fn a_changed_word_changes_only_its_piece() {
        let mut book = told();
        change(&mut book, "looks up", "does not look up");
        let text = "Mara does not look up. \u{201e}You?\u{201c}";
        assert_eq!(all(&book)[1], (By::Mate, text, false));
        assert!(all(&book)[0].2 && all(&book)[2].2);
        assert!(!book.rewrite(book.now, &book.text(book.now)));
        assert!(!book.rewrite(77, "x"));
    }

    #[test]
    fn a_change_at_many_places_keeps_every_piece() {
        let mut book = told();
        let ids: Vec<u32> = book.pieces.iter().map(|piece| piece.id).collect();
        let text = book.text(book.now).replace('e', "3");
        assert!(book.rewrite(book.now, &text));
        assert_eq!(book.text(book.now), text);
        assert_eq!(
            all(&book),
            [
                (By::Writer, "J3m op3ns th3 door.", false),
                (By::Mate, "Mara looks up. \u{201e}You?\u{201c}", true),
                (By::Writer, "\"M3,\" sh3 says.", false),
            ]
        );
        let now: Vec<u32> = book.pieces.iter().map(|piece| piece.id).collect();
        assert_eq!(ids, now);
        let text = format!("*{text}*").replace("\n\n", "*\n\n*");
        assert!(book.rewrite(book.now, &text));
        assert_eq!(book.text(book.now), text);
        let now: Vec<u32> = book.pieces.iter().map(|piece| piece.id).collect();
        assert_eq!(ids, now);
        assert_eq!(all(&book)[2].1, "*\"M3,\" sh3 says.*");
    }

    #[test]
    fn a_remark_and_a_pad_stay_at_their_words_when_many_places_change() {
        let mut book = told();
        let id = book.now;
        let text = book.text(id);
        let from = text.find("looks up").unwrap();
        book.remark(id, from, from + 8, "Why?").unwrap();
        let pin = book.pin(id, text.find("Mara").unwrap(), false);
        let pad = book.new_pad(pin, 0).unwrap();
        assert!(book.rewrite(id, &text.replace('e', "eee")));
        let now = book.text(id);
        let remark = &book.remarks[0];
        assert_eq!(&now[remark.from..remark.until], "looks up");
        let pin = book.pad(pad).unwrap().pin.clone().unwrap();
        assert!(now[book.spot(&pin).unwrap()..].starts_with("Mara looks"));
    }

    #[test]
    fn a_name_is_changed_quickly_in_a_long_chapter() {
        let mut book = book();
        let page = "Mara goes on through the rain and looks for the door again. ".repeat(5);
        for count in 0..400 {
            let by = if count % 2 == 0 { By::Writer } else { By::Mate };
            book.add(by, page.trim(), Vec::new());
        }
        let ids: Vec<u32> = book.pieces.iter().map(|piece| piece.id).collect();
        let text = book.text(book.now).replace("Mara", "Maralind");
        let start = std::time::Instant::now();
        assert!(book.rewrite(book.now, &text));
        let time = start.elapsed();
        println!("changed {} words in {time:?}", book.words());
        assert_eq!(book.text(book.now), text);
        let now: Vec<u32> = book.pieces.iter().map(|piece| piece.id).collect();
        assert_eq!(ids, now);
        assert!(time < std::time::Duration::from_secs(3));
    }

    #[test]
    fn a_new_paragraph_is_a_piece_of_the_writer() {
        let mut book = told();
        change(
            &mut book,
            "\u{201e}You?\u{201c}",
            "\u{201e}You?\u{201c}\n\n",
        );
        assert_eq!(all(&book).len(), 3);
        change(&mut book, "\n\n\n\n", "\n\nA\n\n");
        change(&mut book, "\n\nA\n\n", "\n\nA bell.\n\n");
        assert_eq!(all(&book)[2], (By::Writer, "A bell.", false));
        assert!(all(&book)[1].2 && all(&book).len() == 4);
        let text = format!("{}\n", book.text(book.now));
        book.rewrite(book.now, &text);
        assert_eq!(all(&book).len(), 4);
        book.rewrite(book.now, &format!("{text}O"));
        book.rewrite(book.now, &format!("{text}Oh"));
        assert_eq!(all(&book)[4], (By::Writer, "Oh", false));
    }

    #[test]
    fn words_at_the_end_of_a_piece_belong_to_it() {
        let mut book = told();
        let text = book.text(book.now);
        book.rewrite(book.now, &format!("{text} "));
        assert!(all(&book)[2].2);
        book.rewrite(book.now, &format!("{text} A"));
        assert_eq!(all(&book)[2].1, "\"Me,\" she says. A");
        assert_eq!(book.chapters[0].tail, "");
    }

    #[test]
    fn words_typed_behind_a_piece_in_the_middle_belong_to_it() {
        let mut book = told();
        let end = "Jem opens the door.";
        let mut typed = end.to_owned();
        for letter in " It is dark. Very dark.".chars() {
            let old = format!("{typed}\n\nMara");
            typed.push(letter);
            change(&mut book, &old, &format!("{typed}\n\nMara"));
        }
        let rows = all(&book);
        assert_eq!((rows.len(), rows[0].1), (3, typed.as_str()));
        assert_eq!(rows[1].1, "Mara looks up. \u{201e}You?\u{201c}");
        assert!(rows[1].2 && rows[2].2);
        change(&mut book, "dark.\n\nMara", "dark. \n\nMara");
        change(&mut book, "dark. \n\nMara", "dark. \n\nNobody.\n\nMara");
        assert_eq!(all(&book)[1], (By::Writer, "Nobody.", false));
        assert_eq!(all(&book).len(), 4);
    }

    #[test]
    fn deleting_over_pieces_keeps_what_is_left_of_them() {
        let mut book = told();
        book.learn(crate::notes::Note::open("Who is there?"), book.pieces[1].id);
        change(
            &mut book,
            "the door.\n\nMara looks up. \u{201e}You?\u{201c}\n\n\"Me",
            "a book, \"you",
        );
        let pieces: Vec<&str> = all(&book).iter().map(|piece| piece.1).collect();
        assert_eq!(pieces, ["Jem opens a book, \"you", ",\" she says."]);
        assert!(book.notes.is_empty());
        book.rewrite(book.now, "");
        assert!(book.pieces.is_empty());
        book.rewrite(book.now, "\n\nNew. ");
        assert_eq!(all(&book), [(By::Writer, "New.", false)]);
        assert_eq!(book.text(book.now), "\n\nNew. ");
    }

    #[test]
    fn a_long_text_becomes_pieces_of_a_page() {
        let mut book = told();
        let page = "Jem goes on through the rain. ".repeat(20);
        let whole = vec![page.trim(); 30].join("\n\n");
        let text = format!("{}\n\n{whole}", book.text(book.now));
        book.rewrite(book.now, &text);
        assert_eq!(book.text(book.now), text);
        assert_eq!(book.pieces.len(), 3 + 10);
        assert!(book.pieces[3..].iter().all(|piece| piece.text.len() < LONG));
    }

    #[test]
    fn parts_that_are_left_out_are_never_lost() {
        let mut book = told();
        book.set_out(1, true);
        book.rewrite(book.now, "Nothing.");
        let pieces: Vec<&str> = all(&book).iter().map(|piece| piece.1).collect();
        assert_eq!(pieces, ["Nothing.", "Mara looks up. \u{201e}You?\u{201c}"]);
        book.rewrite(book.now, "");
        assert_eq!(book.pieces.len(), 1);
    }

    #[test]
    fn any_change_gives_exactly_the_new_text() {
        let mut chance = Chance::from(11);
        let bits = [
            "\n",
            "\n\n",
            " ",
            "a",
            "\u{fc}b",
            "Jem says. ",
            "\u{201e}Ja\u{201c}",
            "x\n\ny",
        ];
        for seed in 0..60 {
            let mut book = told();
            if seed % 3 == 0 {
                book.set_out(1, true);
            }
            for _ in 0..60 {
                let mut text: Vec<char> = book.text(book.now).chars().collect();
                let mut pick = |most: usize| chance.number() as usize % (most + 1);
                let from = pick(text.len());
                let until = (from + pick(12)).min(text.len());
                let new: String = (0..pick(3)).map(|_| bits[pick(bits.len() - 1)]).collect();
                text.splice(from..until, new.chars());
                let text: String = text.into_iter().collect();
                book.rewrite(book.now, &text);
                assert_eq!(book.text(book.now), text);
                for piece in &book.pieces {
                    assert_eq!(piece.text.trim(), piece.text);
                    assert!(!piece.text.is_empty() && is_blank(&piece.gap));
                }
                let ids: BTreeSet<u32> = book.pieces.iter().map(|piece| piece.id).collect();
                assert_eq!(ids.len(), book.pieces.len());
            }
        }
    }
}
