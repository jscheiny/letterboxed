use std::{
    collections::HashMap,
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

    let mut word_lookup: HashMap<char, Vec<usize>> = HashMap::new();
    let mut valid_word_indices = vec![];
    for (index, (word, _)) in word_list.iter().enumerate() {
        if !letter_box.is_valid_word(word) {
            continue;
        }
        valid_word_indices.push(index);
        let first_letter = word.chars().next().unwrap();
        word_lookup.entry(first_letter).or_default().push(index);
    }

    let mut shortest_solution = None;
    for first_word_index in valid_word_indices {
        let (first_word, first_word_letter_set) = &word_list[first_word_index];
        let last_letter = first_word.chars().rev().next().unwrap();
        let valid_second_word_indices = &word_lookup[&last_letter];
        for second_word_index in valid_second_word_indices {
            let (second_word, second_word_letter_set) = &word_list[*second_word_index];
            let spanned_letters = first_word_letter_set.union(*second_word_letter_set);
            if spanned_letters != letter_box.letter_set {
                continue;
            }

            println!("{first_word} - {second_word}");
            let solution_length = first_word.len() + second_word.len();

            if let Some((shortest_solution_length, _, _)) = shortest_solution {
                if solution_length < shortest_solution_length {
                    shortest_solution =
                        Some((solution_length, first_word_index, *second_word_index));
                }
            } else {
                shortest_solution = Some((solution_length, first_word_index, *second_word_index));
            }
        }
    }

    if let Some((length, i, j)) = shortest_solution {
        println!("Shortest solution ({length}):");
        println!("{} - {}", word_list[i].0, word_list[j].0);
    }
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
