use crate::pins::paragraphs;
use std::collections::VecDeque;
use std::ops::Range;

const MOST: usize = 600;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pair {
    pub left: String,
    pub right: String,
    pub is_same: bool,
}

fn own(text: &str) -> Vec<&str> {
    let parts = paragraphs(text).map(|own| text[own].trim());
    parts.filter(|own| !own.is_empty()).collect()
}

pub(crate) fn alike(one: &[&str], two: &[&str]) -> Vec<(usize, usize)> {
    let start = one.iter().zip(two).take_while(|(one, two)| one == two);
    let start = start.count();
    let (left, right) = (&one[start..], &two[start..]);
    let end = left.iter().rev().zip(right.iter().rev());
    let end = end.take_while(|(one, two)| one == two).count();
    let (left, right) = (&left[..left.len() - end], &right[..right.len() - end]);
    let mut pairs: Vec<(usize, usize)> = (0..start).map(|at| (at, at)).collect();
    if left.len() <= MOST && right.len() <= MOST {
        let inside = longest(left, right).into_iter();
        pairs.extend(inside.map(|(one, two)| (start + one, start + two)));
    }
    pairs.extend((0..end).map(|at| (one.len() - end + at, two.len() - end + at)));
    pairs
}

fn longest(one: &[&str], two: &[&str]) -> Vec<(usize, usize)> {
    let mut most = vec![vec![0_usize; two.len() + 1]; one.len() + 1];
    for left in (0..one.len()).rev() {
        for right in (0..two.len()).rev() {
            most[left][right] = if one[left] == two[right] {
                most[left + 1][right + 1] + 1
            } else {
                most[left + 1][right].max(most[left][right + 1])
            };
        }
    }
    let (mut left, mut right) = (0, 0);
    let mut pairs = Vec::new();
    while left < one.len() && right < two.len() {
        if one[left] == two[right] {
            pairs.push((left, right));
            (left, right) = (left + 1, right + 1);
        } else if most[left + 1][right] >= most[left][right + 1] {
            left += 1;
        } else {
            right += 1;
        }
    }
    pairs
}

pub fn compare(left: &str, right: &str) -> Vec<Pair> {
    let (one, two) = (own(left), own(right));
    let mut same: VecDeque<(usize, usize)> = alike(&one, &two).into();
    same.push_back((one.len(), two.len()));
    let mut pairs = Vec::new();
    let (mut left, mut right) = (0, 0);
    for (at, to) in same {
        let long = (at - left).max(to - right);
        let text = |own: &[&str], range: Range<usize>, row: usize| {
            let own = own[range].get(row).copied();
            own.unwrap_or_default().to_owned()
        };
        pairs.extend((0..long).map(|row| Pair {
            left: text(&one, left..at, row),
            right: text(&two, right..to, row),
            is_same: false,
        }));
        if let (Some(one), Some(two)) = (one.get(at), two.get(to)) {
            pairs.push(Pair {
                left: (*one).to_owned(),
                right: (*two).to_owned(),
                is_same: true,
            });
        }
        (left, right) = (at + 1, to + 1);
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(left: &str, right: &str) -> Vec<(String, String, bool)> {
        let split = |text: &str| text.split(' ').collect::<Vec<_>>().join("\n\n");
        let pairs = compare(&split(left), &split(right)).into_iter();
        pairs
            .map(|own| (own.left, own.right, own.is_same))
            .collect()
    }

    fn drawn(left: &str, right: &str) -> String {
        let rows = rows(left, right).into_iter();
        let rows = rows.map(|(one, two, is_same)| {
            let sign = if is_same { "=" } else { "|" };
            format!("{one}{sign}{two}")
        });
        rows.collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn paragraphs_that_are_the_same_stand_beside_each_other() {
        assert_eq!(drawn("a b c", "a b c"), "a=a b=b c=c");
        assert_eq!(drawn("a b c", "a x c"), "a=a b|x c=c");
        assert_eq!(drawn("a b c", "a c"), "a=a b| c=c");
        assert_eq!(drawn("a c", "a x y c"), "a=a |x |y c=c");
        assert_eq!(drawn("a b c d e", "b x d e f"), "a| b=b c|x d=d e=e |f");
        assert_eq!(drawn("a a b", "a b b"), "a=a a|b b=b");
        assert_eq!(drawn("a", "b"), "a|b");
        assert_eq!(compare("", ""), []);
        assert_eq!(drawn("", "a"), "|a");
    }

    #[test]
    fn a_long_passage_is_compared_without_a_table() {
        let long = |word: &str| {
            let own = (0..2000).map(|count| format!("{word}{count}"));
            format!("start\n\n{}\n\nend", own.collect::<Vec<_>>().join("\n\n"))
        };
        let pairs = compare(&long("a"), &long("b"));
        assert_eq!(pairs.len(), 2002);
        assert!(pairs[0].is_same && pairs[2001].is_same && !pairs[1000].is_same);
    }
}
