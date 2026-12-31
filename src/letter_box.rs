use crate::letter_utils::get_alphabet_letter_index;

pub struct LetterBox {
    side_lookup: Vec<i8>,
}

impl LetterBox {
    pub fn new(input: &str) -> LetterBox {
        let mut side_lookup = vec![-1; 26];
        for (index, letter) in input.chars().enumerate() {
            let side = (index as i8) / 3;
            println!("{letter} {side}");
            side_lookup[get_alphabet_letter_index(letter)] = side;
        }

        LetterBox { side_lookup }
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
