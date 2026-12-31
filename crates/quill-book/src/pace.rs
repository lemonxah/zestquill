use crate::book::Book;
use crate::genre::Degree;
use serde::{Deserialize, Serialize};

pub const ON_PAGE: usize = 280;
const MOST_PAGES: u16 = 5000;
const MOST_VOLUMES: u8 = 99;
const BRIEF: u32 = 120;
const USUAL: u32 = 380;
const THICK: u32 = 1200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pace {
    Fast,
    Medium,
    Slow,
    Slowest,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    pub pages: u16,
    pub volume: u8,
    pub volumes: u8,
}

impl Pace {
    pub const ALL: [Self; 4] = [Self::Fast, Self::Medium, Self::Slow, Self::Slowest];

    pub fn name(self) -> &'static str {
        match self {
            Self::Fast => "Fast",
            Self::Medium => "Medium",
            Self::Slow => "Slow",
            Self::Slowest => "Very slow",
        }
    }

    pub fn is_slow(self) -> bool {
        matches!(self, Self::Slow | Self::Slowest)
    }
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn checked(self) -> Self {
        let volumes = self.volumes.min(MOST_VOLUMES);
        Self {
            pages: self.pages.min(MOST_PAGES),
            volume: self.volume.min(volumes.max(1)),
            volumes,
        }
    }

    pub fn is_series(&self) -> bool {
        self.volumes > 1
    }

    pub fn volume(&self) -> u8 {
        self.volume.max(1)
    }

    pub fn pace(&self) -> Option<Pace> {
        let all = u32::from(self.pages) * u32::from(self.volumes.max(1));
        let pace = if all <= BRIEF {
            Pace::Fast
        } else if all <= USUAL {
            Pace::Medium
        } else if all <= THICK {
            Pace::Slow
        } else {
            Pace::Slowest
        };
        (all > 0).then_some(pace)
    }
}

impl Book {
    pub fn pace(&self) -> Pace {
        let by_genre = match self.genre.pace {
            Degree::Low => Pace::Slow,
            Degree::Middle => Pace::Medium,
            Degree::High => Pace::Fast,
        };
        let chosen = self.way.pace.or_else(|| self.way.plan.pace());
        chosen.unwrap_or(by_genre)
    }

    pub fn set_pace(&mut self, pace: Option<Pace>) {
        self.way.pace = pace;
        self.genre.pace = Degree::Middle;
    }

    pub fn page_now(&self) -> usize {
        self.words() / ON_PAGE + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::book::By;
    use crate::samples::book;

    fn plan(pages: u16, volumes: u8) -> Plan {
        Plan {
            pages,
            volumes,
            ..Plan::default()
        }
    }

    #[test]
    fn the_planned_length_gives_the_pace_until_one_is_chosen() {
        let paces = [
            (50, 1, Pace::Fast),
            (300, 0, Pace::Medium),
            (800, 1, Pace::Slow),
            (800, 10, Pace::Slowest),
            (100, 10, Pace::Slow),
        ];
        let mut book = book();
        assert_eq!(book.pace(), Pace::Medium);
        book.genre.pace = Degree::High;
        assert_eq!(book.pace(), Pace::Fast);
        for (pages, volumes, pace) in paces {
            book.way.plan = plan(pages, volumes);
            assert_eq!(book.pace(), pace, "{pages} {volumes}");
        }
        book.set_pace(Some(Pace::Fast));
        assert_eq!(book.pace(), Pace::Fast);
        book.set_pace(None);
        assert_eq!(book.pace(), Pace::Slow);
    }

    #[test]
    fn numbers_stay_in_their_range() {
        let own = Plan {
            pages: 9999,
            volume: 12,
            volumes: 10,
        };
        let own = own.checked();
        assert_eq!((own.pages, own.volume, own.volumes), (5000, 10, 10));
        assert!(own.is_series() && !Plan::default().is_series());
        assert_eq!(Plan::default().volume(), 1);
    }

    #[test]
    fn the_page_is_counted_from_the_words() {
        let mut book = book();
        assert_eq!(book.page_now(), 1);
        book.add(By::Writer, &"word ".repeat(600), Vec::new());
        assert_eq!(book.page_now(), 3);
    }
}
