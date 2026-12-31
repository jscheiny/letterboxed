use crate::letter_set::LetterSet;

pub fn get_alphabet_letter_set(word: &str) -> LetterSet {
    let mut letter_set = LetterSet::new();
    for letter in word.chars() {
        letter_set.add(get_alphabet_letter_index(letter) as usize);
    }
    letter_set
}

pub fn get_alphabet_letter_index(letter: char) -> usize {
    (letter as u8 - b'A') as usize
}
