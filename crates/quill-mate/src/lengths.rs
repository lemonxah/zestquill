use quill_book::genre::Degree;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lengths([usize; 3]);

impl Default for Lengths {
    fn default() -> Self {
        Self([30, 60, 140])
    }
}

fn place(turns: Degree) -> usize {
    match turns {
        Degree::Low => 0,
        Degree::Middle => 1,
        Degree::High => 2,
    }
}

impl Lengths {
    pub const LEAST: usize = 10;
    pub const MOST: usize = 2000;

    pub fn new(words: [usize; 3]) -> Self {
        Self(words.map(|own| own.clamp(Self::LEAST, Self::MOST)))
    }

    pub fn words(self) -> [usize; 3] {
        self.0
    }

    pub fn of(self, turns: Degree) -> usize {
        self.0[place(turns)]
    }

    pub fn set(&mut self, turns: Degree, words: usize) -> bool {
        let is_fine = (Self::LEAST..=Self::MOST).contains(&words);
        if is_fine {
            self.0[place(turns)] = words;
        }
        is_fine
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lengths_that_can_be_written_are_taken() {
        let mut lengths = Lengths::new([0, 60, 90_000]);
        assert_eq!(lengths.words(), [10, 60, 2000]);
        assert!(lengths.set(Degree::High, 500) && !lengths.set(Degree::High, 5));
        assert!(!lengths.set(Degree::Low, 2001));
        assert_eq!(lengths.of(Degree::High), 500);
    }
}
