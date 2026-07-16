// https://leetcode.com/problems/merge-strings-alternately/description/

pub struct Solution;

// O(m+n) time
// O(m+n) space
impl Solution {
    pub fn merge_alternately(word1: String, word2: String) -> String {
        let word1_len = word1.len();
        let word2_len = word2.len();
        let mut word1_chars = word1.chars();
        let mut word2_chars = word2.chars();

        // O(m+n) space
        let mut result = String::with_capacity(word1_len + word2_len);

        // O(2*min(m,n)) time
        // Iterating based on max length produces useless IF checks on empty iterators.
        // Instead, we iterate the min length then add the remaning chars.
        for _ in 0..word1_len.min(word2_len) {
            if let Some(ch) = word1_chars.next() {
                result.push(ch);
            }
            if let Some(ch) = word2_chars.next() {
                result.push(ch);
            }
        }
        // O(|m-n| time
        result.extend(word1_chars);
        result.extend(word2_chars);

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
