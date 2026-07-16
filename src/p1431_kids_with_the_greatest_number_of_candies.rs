// https://leetcode.com/problems/kids-with-the-greatest-number-of-candies/description/

pub struct Solution;

impl Solution {
    // O(n) time and space
    pub fn kids_with_candies(candies: Vec<i32>, extra_candies: i32) -> Vec<bool> {
        // O(n) space
        let mut result = Vec::with_capacity(candies.len());

        // O(n) time
        let check = candies.iter().max().unwrap() - extra_candies;
        for i in 0..candies.len() {
            if candies[i] >= check {
                result.push(true);
            } else {
                result.push(false);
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
            Solution::kids_with_candies(vec![2, 3, 5, 1, 3], 3),
            vec![true, true, true, false, true]
        );
    }

    #[test]
    fn test_2() {
        assert_eq!(
            Solution::kids_with_candies(vec![4, 2, 1, 1, 2], 1),
            vec![true, false, false, false, false]
        );
    }

    #[test]
    fn test_3() {
        assert_eq!(
            Solution::kids_with_candies(vec![12, 1, 12], 10),
            vec![true, false, true]
        );
    }
}
