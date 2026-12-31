use std::{
    error::Error,
    fs::File,
    io::{self, BufReader, prelude::*},
};

use crate::letter_set::LetterSet;

mod letter_set;

fn main() {
    let word_list = read_word_list("lexicon.txt").expect("lexicon.txt should exist");
    println!("{}", word_list.len());

    print!("Enter letter sequence: ");
    let _ = io::stdout().flush();
    let mut letter_box = String::new();
    let stdin = io::stdin();
    stdin.lock().read_line(&mut letter_box).unwrap();
    letter_box = letter_box.trim().to_string();

    let box_letter_set = get_alphabet_letter_set(&letter_box);
    let mut count = 0;
    for (word, word_letter_set) in &word_list {
        if (*word_letter_set - box_letter_set).is_empty() {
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

fn get_alphabet_letter_set(word: &str) -> LetterSet {
    let mut letter_set = LetterSet::new();
    for letter in word.chars() {
        letter_set.add(get_alphabet_letter_index(letter) as usize);
    }
    letter_set
}

fn get_alphabet_letter_index(letter: char) -> u8 {
    letter as u8 - b'A'
}
