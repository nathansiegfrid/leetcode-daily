// https://leetcode.com/problems/fizz-buzz/description/

pub struct Solution;

// Time: O(n)
// Space: O(n)
impl Solution {
    pub fn fizz_buzz(n: i32) -> Vec<String> {
        // Changing Vec::new to Vec::with_capacity decreased memory usage from 2.8MB to 2.6MB.
        let mut result: Vec<String> = Vec::with_capacity(n as usize);
        for i in 1..=n {
            result.push(if i % 3 == 0 && i % 5 == 0 {
                "FizzBuzz".to_string()
            } else if i % 3 == 0 {
                "Fizz".to_string()
            } else if i % 5 == 0 {
                "Buzz".to_string()
            } else {
                i.to_string()
            });
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // to_string is not needed here because &str and String
    // implement PartialEq for each other.

    #[test]
    fn test_1() {
        assert_eq!(Solution::fizz_buzz(3), vec!["1", "2", "Fizz"]);
    }

    #[test]
    fn test_2() {
        assert_eq!(Solution::fizz_buzz(5), vec!["1", "2", "Fizz", "4", "Buzz"]);
    }

    #[test]
    fn test_3() {
        assert_eq!(
            Solution::fizz_buzz(15),
            vec![
                "1", "2", "Fizz", "4", "Buzz", "Fizz", "7", "8", "Fizz", "Buzz", "11", "Fizz",
                "13", "14", "FizzBuzz"
            ]
        );
    }
}
