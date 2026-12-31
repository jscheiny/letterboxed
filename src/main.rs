use std::{
    error::Error,
    fs::File,
    io::{BufReader, prelude::*},
};

// Today: SCEKAUQIVJLR
// Yesterday: TOGIBRUNWALH

use crate::{letter_box::LetterBox, letter_set::LetterSet, letter_utils::get_alphabet_letter_set};

mod letter_box;
mod letter_set;
mod letter_utils;

fn main() {
    let word_list = read_word_list("lexicon.txt").expect("lexicon.txt should exist");
    println!("{}", word_list.len());

    let letter_box = LetterBox::new("SCEKAUQIVJLR");

    let mut count = 0;
    for (word, _) in &word_list {
        if letter_box.is_valid_word(word) {
            count += 1;
            println!("{word}");
        }
    }
    println!("{count}");
    // let box_index_lookup =
}

fn read_word_list(path: &str) -> Result<Vec<(String, LetterSet)>, Box<dyn Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut result = vec![];
    for line in reader.lines() {
        let word = line?;
        let letter_set = get_alphabet_letter_set(&word);
        result.push((word, letter_set));
    }

    Ok(result)
}
