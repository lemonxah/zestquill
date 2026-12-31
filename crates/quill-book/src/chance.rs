use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
pub struct Chance(u32);

pub fn mixed(seed: u32, number: u32) -> u32 {
    let mut mixed = seed ^ number.wrapping_mul(0x9e37_79b9);
    mixed = (mixed ^ (mixed >> 16)).wrapping_mul(0x85eb_ca6b);
    mixed = (mixed ^ (mixed >> 13)).wrapping_mul(0xc2b2_ae35);
    mixed ^ (mixed >> 16)
}

pub fn part(seed: u32, number: u32) -> f32 {
    f32::from(u16::try_from(mixed(seed, number) >> 16).unwrap_or(0)) / 65536.0
}

pub fn side(seed: u32) -> f32 {
    if part(seed, 77) < 0.5 { -1.0 } else { 1.0 }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn one_of(seed: u32, count: usize) -> usize {
    ((part(seed, 3) * count as f32) as usize).min(count.saturating_sub(1))
}

impl Default for Chance {
    fn default() -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        Self(now.map_or(1, |now| now.subsec_nanos() ^ std::process::id()))
    }
}

impl Chance {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from(seed: u32) -> Self {
        Self(seed)
    }

    pub fn number(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(1);
        mixed(self.0, 7)
    }

    pub fn part(&mut self) -> f32 {
        let seed = self.number();
        part(seed, 0)
    }

    pub fn between(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.part()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_spread_over_the_whole_range() {
        let mut chance = Chance::from(3);
        let parts: Vec<f32> = (0..1000).map(|_| chance.part()).collect();
        assert!(parts.iter().all(|part| (0.0..1.0).contains(part)));
        for tenth in 0..10_u8 {
            let from = f32::from(tenth) / 10.0;
            let count = parts
                .iter()
                .filter(|part| (from..from + 0.1).contains(*part));
            assert!((60..140).contains(&count.count()), "{from}");
        }
    }
}
