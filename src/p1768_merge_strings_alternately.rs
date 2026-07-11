// https://leetcode.com/problems/merge-strings-alternately/description/

pub struct Solution;

impl Solution {
    pub fn merge_alternately(word1: String, word2: String) -> String {
        let word1_len = word1.len();
        let word2_len = word2.len();
        let mut word1_chars = word1.chars();
        let mut word2_chars = word2.chars();

        let mut result = String::with_capacity(word1_len + word2_len);

        for _ in 0..word1_len.max(word2_len) {
            if let Some(ch) = word1_chars.next() {
                result.push(ch);
            }
            if let Some(ch) = word2_chars.next() {
                result.push(ch);
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(
            Solution::merge_alternately("abc".to_string(), "pqr".to_string()),
            "apbqcr"
        );
    }

    #[test]
    fn test_2() {
        assert_eq!(
            Solution::merge_alternately("ab".to_string(), "pqrs".to_string()),
            "apbqrs"
        );
    }

    #[test]
    fn test_3() {
        assert_eq!(
            Solution::merge_alternately("abcd".to_string(), "pq".to_string()),
            "apbqcd"
        );
    }
}
