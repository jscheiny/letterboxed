use std::ops::Sub;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LetterSet(u64);

impl LetterSet {
    pub fn new() -> LetterSet {
        LetterSet(0)
    }

    pub fn add(&mut self, value: usize) {
        self.0 |= Self::flag(value)
    }

    pub fn intersection(&self, other: LetterSet) -> LetterSet {
        LetterSet(self.0 & other.0)
    }

    pub fn union(&self, other: LetterSet) -> LetterSet {
        LetterSet(self.0 | other.0)
    }

    pub fn invert(&self, max_value: usize) -> LetterSet {
        let max_flag = Self::flag(max_value);
        let full_ones = max_flag - 1;
        LetterSet(full_ones & !self.0)
    }

    fn flag(value: usize) -> u64 {
        1 << value
    }
}

impl Sub for LetterSet {
    type Output = LetterSet;

    fn sub(self, rhs: Self) -> Self::Output {
        let intersection = self.intersection(rhs).invert(26);
        self.intersection(intersection)
    }
}
