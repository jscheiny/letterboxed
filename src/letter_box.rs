use crate::{
    letter_set::LetterSet,
    letter_utils::{get_alphabet_letter_index, get_alphabet_letter_set},
};

pub struct LetterBox {
    pub letter_set: LetterSet,
    side_lookup: Vec<i8>,
}

impl LetterBox {
    pub fn new(input: &str) -> LetterBox {
        let letter_set = get_alphabet_letter_set(input);

        let mut side_lookup = vec![-1; 26];
        for (index, letter) in input.chars().enumerate() {
            let side = (index as i8) / 3;
            side_lookup[get_alphabet_letter_index(letter)] = side;
        }

        LetterBox {
            letter_set,
            side_lookup,
        }
    }

    pub fn is_valid_word(&self, word: &str) -> bool {
        let mut previous_letter_side = -1;
        for letter in word.chars() {
            let side = self.side_lookup[get_alphabet_letter_index(letter)];
            if side == -1 || side == previous_letter_side {
                return false;
            }
            previous_letter_side = side;
        }

        true
    }
}
