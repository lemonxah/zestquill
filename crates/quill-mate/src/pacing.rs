use quill_book::book::Book;
use quill_book::pace::Pace;

const FAST: &str = "Pace: quick. Every piece moves the story on by a clear step, and at its end something is different. Ways, meals, waiting and sleep take half a sentence. One exact detail is enough for a place.";
const SLOW: &str = "Pace: slow. There is a lot of room in this book. Tell the moment in the order in which it happens and sum nothing up. Show where people are: light, sounds, smells, the weather, things and what they are made of, clothes, food, what hands do. People talk about more than the plot, they hesitate, remember and think. The story flows from one small thing to the next. The plot moves by one small step at most in a piece, nothing is solved quickly, and nobody tells a secret in passing.";
const SLOWEST: &str = "Pace: very slow. This is a very long story and a piece covers only a few minutes of it. Tell every moment fully, in the order in which it happens, and sum nothing up. Show where people are: light, sounds, smells, the weather, things and what they are made of, clothes, food, what hands do, and what these things mean to the people. They talk about more than the plot, they hesitate, remember and think. The story flows from one small thing to the next. No turn, no discovery and no danger comes by itself: big things happen only if the author asks for them, and then they get as much room as they need. Time does not jump.";
const FAST_NOW: &str =
    "Pace: quick. At the end of this piece the story has moved on by a clear step.";
const SLOW_NOW: &str = "Pace: slow. Stay close to this moment and describe it with care. One small step of the plot at most, no jump in time and no summary.";
const SLOWEST_NOW: &str = "Pace: very slow. Only the next few minutes, told fully: the place, the things, the people, what they think and say. No turn of the plot, no jump in time and no summary, unless it is asked for here.";

fn stand(book: &Book, now: usize) -> Option<String> {
    let plan = book.way.plan;
    let pages = usize::from(plan.pages);
    if pages == 0 {
        return None;
    }
    let is_last = plan.volume() >= plan.volumes;
    let part = match now * 100 / pages {
        0..5 => {
            "This is the very beginning: people and places are only just met, and nearly everything still lies ahead."
        }
        5..25 => "This is an early part: things begin and none of them ends yet.",
        25..75 => "This is the middle: things grow and get harder, the end is far away.",
        75..92 => "This is the last quarter: what was begun starts to come together.",
        _ if is_last => "This is the end: the open lines find their end now, one after the other.",
        _ => {
            "This is the end of this volume: it finds an end of its own, and the large lines stay open for the next one."
        }
    };
    let series = if plan.is_series() {
        format!(", volume {} of {}", plan.volume(), plan.volumes)
    } else {
        String::new()
    };
    Some(format!(
        "The book is planned with {pages} pages{series}, and this is page {now}. {part}"
    ))
}

pub fn told(book: &Book) -> String {
    told_at(book, book.page_now())
}

pub fn told_at(book: &Book, page: usize) -> String {
    let pace = match book.pace() {
        Pace::Fast => FAST,
        Pace::Medium => "",
        Pace::Slow => SLOW,
        Pace::Slowest => SLOWEST,
    };
    let mut text = String::new();
    for part in [pace, stand(book, page).as_deref().unwrap_or_default()] {
        if !part.is_empty() {
            text.push_str(&format!("{part}\n"));
        }
    }
    text
}

pub fn reminder(book: &Book) -> Option<&'static str> {
    match book.pace() {
        Pace::Fast => Some(FAST_NOW),
        Pace::Medium => None,
        Pace::Slow => Some(SLOW_NOW),
        Pace::Slowest => Some(SLOWEST_NOW),
    }
}

pub fn chance_of_turns(book: &Book) -> f32 {
    match book.pace() {
        Pace::Fast => 1.4,
        Pace::Medium => 1.0,
        Pace::Slow => 0.4,
        Pace::Slowest => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quill_book::book::By;
    use quill_book::pace::Plan;
    use quill_book::samples::book;

    #[test]
    fn the_place_in_a_planned_book_is_told() {
        let mut book = book();
        assert_eq!(told(&book), "");
        assert_eq!(reminder(&book), None);
        book.way.plan = Plan {
            pages: 800,
            volume: 1,
            volumes: 10,
        };
        let text = told(&book);
        assert!(text.starts_with(SLOWEST));
        assert!(text.contains("800 pages, volume 1 of 10, and this is page 1. This is the very"));
        assert_eq!(chance_of_turns(&book).to_bits(), 0.0_f32.to_bits());
        book.way.plan = Plan {
            pages: 10,
            ..Plan::default()
        };
        book.add(By::Writer, &"word ".repeat(280 * 9 + 10), Vec::new());
        let text = told(&book);
        assert!(text.starts_with(FAST) && text.contains("10 pages, and this is page 10"));
        assert!(text.contains("the open lines find their end"));
        book.way.plan.volumes = 3;
        assert!(told(&book).contains("stay open for the next one"));
        book.set_pace(Some(Pace::Medium));
        assert!(told(&book).starts_with("The book is planned"));
    }
}
