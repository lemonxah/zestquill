use std::ops::Range;

pub const BREAK: &str = "***";
const BREAKS: [&str; 6] = ["***", "* * *", "* * * *", "#", "---", "\u{2042}"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Look {
    pub is_italic: bool,
    pub is_bold: bool,
    pub is_small: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Run {
    pub text: String,
    pub look: Look,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub text: String,
    pub runs: Vec<(Range<usize>, Look)>,
    hidden: Vec<Range<usize>>,
}

struct Star {
    at: usize,
    long: usize,
    is_open: bool,
    is_close: bool,
    is_inside: bool,
}

pub fn is_break(source: &str) -> bool {
    BREAKS.contains(&source.trim())
}

fn stars(source: &str) -> (Vec<Star>, Vec<Range<usize>>) {
    let mut stars: Vec<Star> = Vec::new();
    let mut slashes = Vec::new();
    let mut before: Option<char> = None;
    let mut letters = source.char_indices().peekable();
    while let Some((at, letter)) = letters.next() {
        let is_slash = letter == '\\';
        if is_slash
            && letters
                .peek()
                .is_some_and(|(_, next)| matches!(next, '*' | '\\'))
        {
            slashes.push(at..at + 1);
            before = letters.next().map(|(_, letter)| letter);
            continue;
        }
        if letter != '*' {
            before = Some(letter);
            continue;
        }
        let mut long = 1;
        while letters.next_if(|(_, next)| *next == '*').is_some() {
            long += 1;
        }
        let after = source[at + long..].chars().next();
        stars.push(Star {
            at,
            long,
            is_open: after.is_some_and(|after| !after.is_whitespace()),
            is_close: before.is_some(),
            is_inside: before.is_some_and(char::is_alphanumeric)
                && after.is_some_and(char::is_alphanumeric),
        });
        before = Some('*');
    }
    (stars, slashes)
}

fn pairs(source: &str, stars: &[Star], long: usize) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    let mut open: Option<(usize, bool)> = None;
    for star in stars
        .iter()
        .filter(|star| star.long == 3 || star.long == long)
    {
        let place = if star.long == 3 && long == 2 {
            star.at + 1
        } else {
            star.at
        };
        match open {
            Some((from, is_inside)) if star.is_close => {
                let text = &source[from + long..place];
                let is_split = is_inside && star.is_inside && text.contains(char::is_whitespace);
                if text.trim_matches('*').is_empty() || is_split {
                    open = star.is_open.then_some((place, star.is_inside));
                } else {
                    pairs.push((from, place));
                    open = None;
                }
            }
            _ if star.is_open => open = Some((place, star.is_inside)),
            _ => {}
        }
    }
    pairs
}

impl Shown {
    pub fn plain(source: &str) -> Self {
        Self {
            text: source.to_owned(),
            runs: vec![(0..source.len(), Look::default())],
            hidden: Vec::new(),
        }
    }

    pub fn of(source: &str) -> Self {
        if !source.contains(['*', '\\']) || is_break(source) {
            return Self::plain(source);
        }
        let (stars, mut hidden) = stars(source);
        let (italic, bold) = (pairs(source, &stars, 1), pairs(source, &stars, 2));
        let marks = italic.iter().map(|pair| (pair, 1));
        let marks = marks.chain(bold.iter().map(|pair| (pair, 2)));
        for ((from, until), long) in marks {
            hidden.push(*from..from + long);
            hidden.push(*until..until + long);
        }
        hidden.sort_by_key(|range| range.start);
        let is_in = |pairs: &[(usize, usize)], at: usize| {
            pairs
                .iter()
                .any(|(from, until)| (*from..*until).contains(&at))
        };
        let mut shown = Self::default();
        let mut from = 0;
        let ends = hidden.iter().cloned();
        for gap in ends.chain(std::iter::once(source.len()..source.len())) {
            if gap.start > from {
                let look = Look {
                    is_italic: is_in(&italic, from),
                    is_bold: is_in(&bold, from),
                    is_small: false,
                };
                let start = shown.text.len();
                shown.text.push_str(&source[from..gap.start]);
                let end = shown.text.len();
                match shown.runs.last_mut() {
                    Some((range, last)) if *last == look => range.end = end,
                    _ => shown.runs.push((start..end, look)),
                }
            }
            from = from.max(gap.end);
        }
        if shown.runs.is_empty() {
            shown.runs.push((0..0, Look::default()));
        }
        shown.hidden = hidden;
        shown
    }

    pub fn source(&self, at: usize) -> usize {
        let mut source = at;
        for gap in &self.hidden {
            if gap.start >= source {
                break;
            }
            source += gap.len();
        }
        source
    }

    pub fn place(&self, source: usize) -> usize {
        let before = self.hidden.iter().take_while(|gap| gap.start < source);
        let gone: usize = before.map(|gap| gap.end.min(source) - gap.start).sum();
        (source - gone).min(self.text.len())
    }

    pub fn is_plain(&self) -> bool {
        self.hidden.is_empty()
    }

    pub fn look(&self, at: usize) -> Look {
        let run = self.runs.iter().rfind(|(range, _)| range.start < at);
        run.or(self.runs.first())
            .map_or(Look::default(), |(_, look)| *look)
    }

    pub fn pieces(&self) -> Vec<Run> {
        self.part(0..self.text.len())
    }

    pub fn part(&self, range: Range<usize>) -> Vec<Run> {
        let runs = self.runs.iter().filter_map(|(own, look)| {
            let own = own.start.max(range.start)..own.end.min(range.end);
            (own.start < own.end).then(|| Run {
                text: self.text[own].to_owned(),
                look: *look,
            })
        });
        runs.collect()
    }
}

fn mark(source: &mut String, from: Look, to: Look) {
    if from.is_italic != to.is_italic {
        source.push('*');
    }
    if from.is_bold != to.is_bold {
        source.push_str("**");
    }
}

fn escaped(text: &str) -> String {
    text.replace('\\', "\\\\").replace('*', "\\*")
}

fn push(all: &mut Vec<Run>, text: &str, look: Look) {
    match all.last_mut() {
        _ if text.is_empty() => {}
        Some(last) if last.look == look => last.text.push_str(text),
        _ => all.push(Run {
            text: text.to_owned(),
            look,
        }),
    }
}

fn trimmed(runs: &[Run]) -> Vec<Run> {
    let mut whole: Vec<Run> = Vec::new();
    for run in runs {
        push(&mut whole, &run.text, run.look);
    }
    let mut all = Vec::new();
    for (place, run) in whole.iter().enumerate() {
        let before = place
            .checked_sub(1)
            .map_or(Look::default(), |at| whole[at].look);
        let after = whole.get(place + 1).map_or(Look::default(), |run| run.look);
        let shared = |other: Look| Look {
            is_italic: run.look.is_italic && other.is_italic,
            is_bold: run.look.is_bold && other.is_bold,
            is_small: false,
        };
        let text = run.text.trim();
        if text.is_empty() {
            let own = Look {
                is_italic: before.is_italic && after.is_italic,
                is_bold: before.is_bold && after.is_bold,
                is_small: false,
            };
            push(&mut all, &run.text, own);
            continue;
        }
        let start = run.text.len() - run.text.trim_start().len();
        push(&mut all, &run.text[..start], shared(before));
        push(&mut all, text, run.look);
        push(&mut all, &run.text[start + text.len()..], shared(after));
    }
    all
}

fn write(runs: &[Run], is_bare: bool) -> String {
    let mut source = String::new();
    let mut look = Look::default();
    for run in runs {
        mark(&mut source, look, run.look);
        if is_bare {
            source.push_str(&run.text);
        } else {
            source.push_str(&escaped(&run.text));
        }
        look = run.look;
    }
    mark(&mut source, look, Look::default());
    source
}

pub fn written(runs: &[Run]) -> String {
    let runs = trimmed(runs);
    let bare = write(&runs, true);
    if Shown::of(&bare).pieces() == runs {
        return bare;
    }
    let source = write(&runs, false);
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    if Shown::of(&source).text == text {
        source
    } else {
        escaped(&text)
    }
}

pub fn kept(raw: Option<String>, runs: &[Run]) -> String {
    let raw = raw.filter(|raw| Shown::of(raw).pieces() == trimmed(runs));
    raw.unwrap_or_else(|| written(runs))
}

pub fn without(source: &str, gone: Range<usize>) -> String {
    let shown = Shown::of(source);
    let is_plain = shown.is_plain();
    let raw = is_plain.then(|| [&source[..gone.start], &source[gone.end..]].concat());
    let mut runs = shown.part(0..gone.start);
    runs.extend(shown.part(gone.end..shown.text.len()));
    kept(raw, &runs)
}

pub fn unmarked(source: &str) -> String {
    let paragraphs = source.split("\n\n").map(|own| Shown::of(own).text);
    paragraphs.collect::<Vec<_>>().join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chance::Chance;

    fn looks(source: &str) -> Vec<(String, &'static str)> {
        let word = |look: Look| match (look.is_italic, look.is_bold) {
            (true, true) => "both",
            (true, false) => "italic",
            (false, true) => "bold",
            _ => "",
        };
        let runs = Shown::of(source).pieces().into_iter();
        runs.map(|run| (run.text, word(run.look))).collect()
    }

    fn row(text: &str, look: &'static str) -> (String, &'static str) {
        (text.to_owned(), look)
    }

    #[test]
    fn stars_become_looks() {
        assert_eq!(
            looks("*opens the door* Who's **there**?"),
            [
                row("opens the door", "italic"),
                row(" Who's ", ""),
                row("there", "bold"),
                row("?", "")
            ]
        );
        assert_eq!(looks("***Go!***"), [row("Go!", "both")]);
        assert_eq!(
            looks("**a *b* c**"),
            [row("a ", "bold"), row("b", "both"), row(" c", "bold")]
        );
        assert_eq!(looks("**a***b*"), [row("a", "bold"), row("b", "italic")]);
        assert_eq!(looks("un*believ*able")[1], row("believ", "italic"));
        assert_eq!(looks("*word *"), [row("word ", "italic")]);
    }

    #[test]
    fn stars_that_mark_nothing_stay_in_sight() {
        for text in [
            "5 * 3 * 2",
            "5*3 and 4*2",
            "a*",
            "*",
            "**",
            "****",
            "*open",
            "***",
        ] {
            assert_eq!(looks(text), [row(text, "")]);
        }
        assert_eq!(looks("a \\*b\\* \\\\"), [row("a *b* \\", "")]);
        assert!(is_break(" * * * ") && is_break("***") && !is_break("*** a"));
    }

    #[test]
    fn places_are_found_in_both_directions() {
        let shown = Shown::of("Say *yes* now");
        assert_eq!(shown.text, "Say yes now");
        assert_eq!(
            (shown.source(4), shown.source(5), shown.source(7)),
            (4, 6, 8)
        );
        assert_eq!((shown.place(4), shown.place(5), shown.place(8)), (4, 4, 7));
        assert_eq!(
            (shown.place(9), shown.source(11), shown.place(13)),
            (7, 13, 11)
        );
        assert!(shown.look(5).is_italic && shown.look(7).is_italic && !shown.look(4).is_italic);
    }

    #[test]
    fn what_is_deleted_takes_its_marks_along() {
        assert_eq!(without("Say *yes* now", 4..8), "Say now");
        assert_eq!(without("Say *yes* now", 5..7), "Say *y* now");
        assert_eq!(without("*one two*", 0..3), " *two*");
        assert_eq!(without("*a* b *c*", 1..4), "*ac*");
        assert_eq!(without("a * b", 0..1), " * b");
        assert_eq!(unmarked("*a*\n\n**b** c"), "a\n\nb c");
    }

    #[test]
    fn every_mix_of_looks_is_written_and_read_again() {
        let mut chance = Chance::from(3);
        let bits = [
            "word",
            " and",
            " * ",
            "\u{fc}ber",
            ", ",
            "a",
            "!",
            "\\",
            " x",
        ];
        let mut lost = 0;
        for _ in 0..3000 {
            let mut pick = |most: usize| chance.number() as usize % most;
            let runs: Vec<Run> = (0..1 + pick(5))
                .map(|_| Run {
                    text: (0..1 + pick(2)).map(|_| bits[pick(bits.len())]).collect(),
                    look: Look {
                        is_italic: pick(2) == 0,
                        is_bold: pick(3) == 0,
                        is_small: false,
                    },
                })
                .collect();
            let text: String = runs.iter().map(|run| run.text.as_str()).collect();
            if is_break(&text) {
                continue;
            }
            let source = written(&runs);
            let shown = Shown::of(&source);
            assert_eq!(shown.text, text, "{source:?} {runs:?}");
            lost += usize::from(shown.pieces() != trimmed(&runs));
            for (at, _) in text.char_indices() {
                assert_eq!(shown.place(shown.source(at)), at, "{source:?} {at}");
            }
        }
        assert!(lost < 90, "{lost}");
    }
}
