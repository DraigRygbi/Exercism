use std::collections::HashSet;

pub fn anagrams_for<'a>(word: &str, possible_anagrams: &[&'a str]) -> HashSet<&'a str> {
    possible_anagrams.iter().filter(|&candidate| {
        word.to_lowercase() != candidate.to_lowercase() && normalize(word) == normalize(candidate)
    }).copied().collect()
}

fn normalize(word: &str) -> Vec<char> {
    let mut chars: Vec<char> = word.to_lowercase().chars().collect();
    chars.sort();
    chars
}