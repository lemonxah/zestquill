use crate::points::{Point, Stand};

const DEEP: usize = 64;

fn tail(point: &Point) -> String {
    let mut words = vec![format!("#{}", point.id)];
    if let Some(chapter) = point.chapter {
        words.push(format!("chapter:{chapter}"));
    }
    if !point.lines.is_empty() {
        let lines: Vec<String> = point.lines.iter().map(u32::to_string).collect();
        words.push(format!("lines:{}", lines.join(",")));
    }
    if point.is_folded {
        words.push("folded".into());
    }
    words.extend(point.more.iter().cloned());
    if !point.cards.is_empty() {
        words.push(format!("with:{}", point.cards.join(", ")));
    }
    format!("{{{}}}", words.join(" "))
}

pub fn written(points: &[Point]) -> String {
    fn go(points: &[Point], deep: usize, text: &mut String) {
        for point in points {
            let space = "  ".repeat(deep);
            let (sign, own) = (point.stand.sign(), point.text.trim());
            text.push_str(&format!("{space}- [{sign}] {own} {}\n", tail(point)));
            go(&point.points, deep + 1, text);
        }
    }
    let mut text = String::new();
    go(points, 0, &mut text);
    text
}

fn known(point: &mut Point, tail: &str) {
    let (tail, cards) = tail.split_once("with:").unwrap_or((tail, ""));
    let cards = cards
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty());
    point.cards = cards.map(str::to_owned).collect();
    for word in tail.split_whitespace() {
        if let Some(id) = word.strip_prefix('#') {
            point.id = id.parse().unwrap_or(0);
        } else if let Some(chapter) = word.strip_prefix("chapter:") {
            point.chapter = chapter.parse().ok();
        } else if let Some(lines) = word.strip_prefix("lines:") {
            point.lines = lines
                .split(',')
                .filter_map(|line| line.parse().ok())
                .collect();
        } else if word == "folded" {
            point.is_folded = true;
        } else {
            point.more.push(word.to_owned());
        }
    }
}

fn point(line: &str) -> Option<Point> {
    let rest = line.strip_prefix(['-', '*', '+'])?.trim_start();
    let mut point = Point::default();
    let mut text = rest;
    if let Some(after) = rest.strip_prefix('[') {
        let mut letters = after.chars();
        let sign = letters.next();
        if let Some(after) = letters.as_str().strip_prefix(']') {
            text = after.trim_start();
            point.stand = match sign {
                Some('x' | 'X') => Stand::Written,
                Some('~' | '-') => Stand::Planned,
                _ => Stand::Open,
            };
        }
    }
    if let Some((before, tail)) = text.rsplit_once("{#")
        && let Some(tail) = tail.trim_end().strip_suffix('}')
    {
        known(&mut point, &format!("#{tail}"));
        text = before;
    }
    text.trim().clone_into(&mut point.text);
    Some(point)
}

pub fn read(text: &str) -> Vec<Point> {
    let mut open: Vec<(usize, Point)> = Vec::new();
    let mut points = Vec::new();
    let close = |open: &mut Vec<(usize, Point)>, points: &mut Vec<Point>| {
        if let Some((_, point)) = open.pop() {
            match open.last_mut() {
                Some((_, parent)) => parent.points.push(point),
                None => points.push(point),
            }
        }
    };
    for line in text.lines() {
        let inside = line.trim_start();
        let space = line.len() - inside.len();
        let Some(point) = point(inside) else {
            if let Some((_, last)) = open.last_mut().filter(|_| !inside.trim().is_empty()) {
                last.text = format!("{} {}", last.text, inside.trim());
            }
            continue;
        };
        while open.last().is_some_and(|(own, _)| *own >= space) || open.len() > DEEP {
            close(&mut open, &mut points);
        }
        open.push((space, point));
    }
    while !open.is_empty() {
        close(&mut open, &mut points);
    }
    points
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Book, Shift};

    #[test]
    fn a_tree_is_written_as_a_list_and_read_again() {
        let mut book = Book::new("a");
        let first = book.add_point(None, "Jem comes {to} the inn").unwrap();
        let under = book.add_under(first, "She has no money").unwrap();
        book.add_under(under, "Mara sees it");
        let last = book.add_point(None, "").unwrap();
        book.shift_point(last, Shift::Up);
        let point = book.point_mut(under).unwrap();
        (point.stand, point.chapter, point.is_folded) = (Stand::Planned, Some(4), true);
        (point.cards, point.lines) = (vec!["Jem".into(), "Old Tobin".into()], vec![7, 8]);
        let text = written(&book.points);
        assert!(
            text.contains(
                "  - [~] She has no money {#2 chapter:4 lines:7,8 folded with:Jem, Old Tobin}\n"
            ),
            "{text}"
        );
        assert_eq!(read(&text), book.points);
    }

    #[test]
    fn a_list_written_by_hand_is_understood() {
        let text =
            "# My plan\n\n- One\n    - Two\n      goes on\n    - [x] Three\n* Four\n\t- Five\n";
        let points = read(text);
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].points[0].text, "Two goes on");
        assert_eq!(points[0].points[1].stand, Stand::Written);
        assert_eq!(points[1].points[0].text, "Five");
        assert!(read(&"- x\n".repeat(3)).len() == 3 && read("").is_empty());
        let deep: String = (0..500)
            .map(|deep| format!("{}- x\n", " ".repeat(deep)))
            .collect();
        assert!(!read(&deep).is_empty());
    }
}
