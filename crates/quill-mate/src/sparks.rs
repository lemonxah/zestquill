use super::seeds::draw;
use quill_book::book::Book;
use quill_book::chance::Chance;

const MOST: usize = 2;
const KEPT: usize = 24;
const FROM: usize = 1000;
const UNTIL: usize = 3000;

pub const CLOSE: [&str; 36] = [
    "something goes a little wrong, they laugh about it and go on",
    "one of them says out loud what is wanted, in plain words, and the other bargains",
    "a thing that lies in this room is used, or is in the way",
    "one of them wants to lead, the other does not give it up so easily",
    "they do it much slower than one of them can bear",
    "one of them is told to keep still, and it does not quite work",
    "one of them asks a question in the middle of it and gets an honest answer",
    "a piece of clothing resists, and one of them loses patience with it",
    "one of them finds a spot that the other did not know about",
    "they stop for a breath, look at each other and say something true or silly",
    "cold hands, cold feet or a cold wall belong to it",
    "one of them teases with something that the other said earlier in the story",
    "one of them shows how it should be done",
    "one of them guesses what the other wants, is wrong, and is put right",
    "an old scar, a mark or a callus is noticed, and there is a short story to it",
    "one of them talks the whole time, the other answers only with the body",
    "one of them tries to stay quiet and fails",
    "a rule is made up on the spot, and one of them breaks it",
    "the place itself plays a part: what it is made of, how it creaks, how warm it is",
    "one of them does something for the first time and says so",
    "one of them takes a hand of the other and puts it where it should be",
    "they change places because one of them has had enough of waiting",
    "one of them is proud of something and wants it to be seen",
    "a habit from everyday life shows in how one of them touches",
    "one of them counts, bets or sets a limit, and it does not last",
    "the light changes what they can see of each other",
    "one of them refuses something with a grin and offers something else",
    "one of them is surprised by the strength or the softness of the other",
    "what they know from their work or their past turns out to be useful",
    "one of them says a name in a way that it was not said before",
    "a taste or a smell that belongs only to this day",
    "one of them wants to hear it again and gets it only for a price",
    "they talk about what they thought of each other when they first met",
    "one of them takes the time to look and says what there is to see",
    "one of them is ticklish at the wrong moment",
    "one of them gives an order and is astonished that it is followed",
];

pub const NEARER: [&str; 24] = [
    "one of them finds a poor excuse to stay a little longer",
    "one of them says something bold, and it is not taken back",
    "they do a piece of everyday work together, and there is not enough room for two",
    "one of them wins something and says what the prize is",
    "one of them mends, ties or cleans something that the other wears",
    "one of them notices that the other has been looking and says so",
    "they argue, and the quarrel becomes something else",
    "one of them asks a question that is much too direct",
    "one of them lends the other something to wear",
    "they share one chair, one cup, one blanket or one coat",
    "one of them teaches the other how something is done with the hands",
    "one of them describes to the other what is going to happen, and nothing happens yet",
    "one of them turns the tables, and the other likes it",
    "one of them says no to something small, only to be asked again",
    "one of them tells what they dreamed",
    "they make a bet that both of them want to lose",
    "one of them guesses a secret of the other and is right",
    "one of them leaves a door open on purpose",
    "one of them tastes something from the plate or the hand of the other",
    "one of them praises something about the other that nobody ever praises",
    "one of them pretends not to understand, and both know it",
    "they have to be quiet, and it makes everything worse",
    "one of them takes off something small, a ring, a shoe, a pair of glasses, and it counts",
    "one of them tells the other to come here, and the other lets them wait",
];

fn drawn(book: &mut Book, pool: &[&'static str], from: usize, chance: &mut Chance) -> &'static str {
    let used = book.used.iter().filter_map(|own| own.checked_sub(from));
    let used: Vec<usize> = used.collect();
    let place = draw(chance, pool.len(), &used);
    book.used.push(from + place);
    pool[place]
}

pub fn close(book: &mut Book, chance: &mut Chance, is_near: bool) -> String {
    let (pool, from) = if is_near {
        (&CLOSE[..], FROM)
    } else {
        (&NEARER[..], 2 * FROM)
    };
    let sparks: Vec<&str> = (0..MOST).map(|_| drawn(book, pool, from, chance)).collect();
    let is_ours = |own: &usize| (FROM..UNTIL).contains(own);
    let mut late = book.used.iter().filter(|own| is_ours(own)).count();
    book.used.retain(|own| {
        let is_old = is_ours(own) && late > KEPT;
        late -= usize::from(is_old);
        !is_old
    });
    sparks.join("; or ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seeds::NUDGES;
    use quill_book::samples::book;

    #[test]
    fn ideas_do_not_come_back_soon() {
        let mut book = book();
        book.used = vec![3];
        let mut chance = Chance::from(4);
        let mut seen: Vec<String> = Vec::new();
        for _ in 0..12 {
            let own = close(&mut book, &mut chance, true);
            assert!(!seen.contains(&own));
            seen.push(own);
        }
        assert!(book.used.contains(&3) && book.used.len() <= KEPT + 1);
        assert!(NUDGES.len() < 1000);
        let nearer = close(&mut book, &mut chance, false);
        assert!(NEARER.iter().any(|own| nearer.starts_with(own)));
    }

    #[test]
    fn no_idea_is_a_worn_one() {
        let stale = crate::stale::Stale::default();
        for own in CLOSE.iter().chain(&NEARER) {
            assert_eq!(stale.words(own), None, "{own}");
        }
    }
}
