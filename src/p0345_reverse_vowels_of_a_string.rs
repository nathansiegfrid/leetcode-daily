// https://leetcode.com/problems/reverse-vowels-of-a-string/description/

pub struct Solution;

impl Solution {
    // O(n) time and space
    pub fn reverse_vowels(s: String) -> String {
        #[derive(Clone, Copy)]
        struct Vowel {
            index: usize,
            char: char,
        }

        // O(n) space
        // This is O(n) worst case if all chars are vowels.
        // I'll just make it O(n).
        let mut vowels: Vec<Vowel> = Vec::with_capacity(s.len());

        // O(n) time and space
        let mut chars: Vec<char> = s.chars().collect();
        for i in 0..s.len() {
            let char = chars[i];
            if is_vowel(char) {
                vowels.push(Vowel { index: i, char });
            }
        }

        // O(n) time worst case
        for i in 0..(vowels.len() / 2) {
            let left = vowels[i];
            let right = vowels[vowels.len() - 1 - i];
            chars[left.index] = right.char;
            chars[right.index] = left.char;
        }

        chars.iter().collect()
    }
}

fn is_vowel(c: char) -> bool {
    matches!(c.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(
            Solution::reverse_vowels("IceCreAm".to_string()),
            "AceCreIm".to_string()
        );
    }

    #[test]
    fn test_2() {
        assert_eq!(
            Solution::reverse_vowels("leetcode".to_string()),
            "leotcede".to_string()
        );
    }
}
