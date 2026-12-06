//! Port of `Fuzzy.swift`: typos in the address field still find what they
//! meant. Only a fallback, ranked below exact matches.

/// 1 if every word is in `text` as typed, 0 if one needed a typo forgiven,
/// None if one isn't there. Both are lowercased.
pub fn match_words(typed: &[Vec<u8>], text: &str) -> Option<i32> {
    let text = text.as_bytes();
    let mut slipped = false;
    for word in typed {
        if !contains(text, word) {
            if !nearly(word, text) {
                return None;
            }
            slipped = true;
        }
    }
    Some(if slipped { 0 } else { 1 })
}

/// "dwn" for downloads: the letters in order, starting with the first.
pub fn abbreviates(typed: &str, word: &str) -> bool {
    let mut typed = typed.chars();
    let first = match typed.next() {
        Some(c) => c,
        None => return false,
    };
    if word.chars().next() != Some(first) {
        return false;
    }
    let rest: Vec<char> = typed.collect();
    let mut at = 0;
    for letter in word.chars().skip(1) {
        if at < rest.len() && letter == rest[at] {
            at += 1;
        }
    }
    at == rest.len()
}

pub fn contains(text: &[u8], word: &[u8]) -> bool {
    if word.is_empty() || text.len() < word.len() {
        return false;
    }
    text.windows(word.len()).any(|w| w == word)
}

/// Whether `word` starts a word of `text`: "api" in "team/api", not "rapid".
pub fn starts_word(word: &[u8], text: &[u8]) -> bool {
    if word.is_empty() || text.len() < word.len() {
        return false;
    }
    let anywhere = !in_word(word[0]);
    let mut from = 0;
    while from + word.len() <= text.len() {
        match text[from..].windows(word.len()).position(|w| w == word) {
            Some(hit) => {
                let at = from + hit;
                if anywhere || at == 0 || !in_word(text[at - 1]) {
                    return true;
                }
                from = at + 1;
            }
            None => return false,
        }
    }
    false
}

/// Letters and digits, and anything outside ASCII.
fn in_word(byte: u8) -> bool {
    byte >= 0x80 || byte.is_ascii_digit() || byte.is_ascii_lowercase()
}

/// Whether a word in `text` starts with `typed`, allowing one typo, or two
/// in long words. None under four letters, where a guess is noise.
pub fn nearly(typed: &[u8], text: &[u8]) -> bool {
    let allowed: usize = match typed.len() {
        n if n < 4 => 0,
        n if n < 8 => 1,
        _ => 2,
    };
    if allowed == 0 {
        return false;
    }
    let width = typed.len() + allowed + 1;
    let mut before = vec![0usize; width];
    let mut above = vec![0usize; width];
    let mut row = vec![0usize; width];
    let mut start = 0;
    while start < text.len() {
        if !in_word(text[start]) {
            start += 1;
            continue;
        }
        let mut end = start;
        while end < text.len() && in_word(text[end]) {
            end += 1;
        }
        let word = &text[start..end];
        start = end;
        if word.len() < 2
            || word.len() + allowed < typed.len()
            || !(word[0] == typed[0]
                || (typed.len() > 1 && word.len() > 1 && word[0] == typed[1] && word[1] == typed[0]))
        {
            continue;
        }
        let columns = word.len().min(width - 1);
        for (j, slot) in above.iter_mut().enumerate().take(columns + 1) {
            *slot = j;
        }
        let mut far = false;
        for i in 1..=typed.len() {
            row[0] = i;
            let mut least = i;
            for j in 1..=columns {
                let mut best = (above[j] + 1)
                    .min(row[j - 1] + 1)
                    .min(above[j - 1] + usize::from(typed[i - 1] != word[j - 1]));
                if i > 1 && j > 1 && typed[i - 1] == word[j - 2] && typed[i - 2] == word[j - 1] {
                    best = best.min(before[j - 2] + 1);
                }
                row[j] = best;
                least = least.min(best);
            }
            if least > allowed {
                far = true;
                break;
            }
            std::mem::swap(&mut before, &mut above);
            std::mem::swap(&mut above, &mut row);
        }
        if !far && above[1..=columns].iter().any(|&d| d <= allowed) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_words_score_one() {
        assert_eq!(match_words(&[b"fire".to_vec()], "firefox"), Some(1));
        assert_eq!(match_words(&[b"fox".to_vec(), b"fire".to_vec()], "firefox"), Some(1));
    }

    #[test]
    fn missing_words_score_none() {
        assert_eq!(match_words(&[b"zzz".to_vec()], "firefox"), None);
    }

    #[test]
    fn one_typo_is_forgiven_in_long_words() {
        assert_eq!(match_words(&[b"gogle".to_vec()], "google"), Some(0));
    }

    #[test]
    fn abbreviations_keep_order() {
        assert!(abbreviates("dwn", "downloads"));
        assert!(abbreviates("dl", "downloads"));
        assert!(!abbreviates("xwn", "downloads"));
        assert!(!abbreviates("ndw", "downloads"));
    }

    #[test]
    fn starts_word_respects_boundaries() {
        assert!(starts_word(b"api", b"team/api"));
        assert!(!starts_word(b"api", b"rapid"));
        assert!(starts_word(b"rapid", b"rapid"));
    }
}
