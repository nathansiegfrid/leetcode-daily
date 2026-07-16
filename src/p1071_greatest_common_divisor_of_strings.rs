// https://leetcode.com/problems/greatest-common-divisor-of-strings/description/

pub struct Solution;

impl Solution {
    // O(n*(sqrt(n)+log(n))) =~ O(n^1.5) time
    // O(n) space
    pub fn gcd_of_strings(str1: String, str2: String) -> String {
        // O(n*log(n)) time
        // O(sqrt(n)) space
        let str1_len_divisors = Solution::find_divisors(str1.len());
        let str2_len_divisors = Solution::find_divisors(str2.len());

        // O(sqrt(n)^2) = O(n) time
        // O(sqrt(n)) space
        let mut common_len_divisors = Vec::new();
        for i in str1_len_divisors {
            if str2_len_divisors.contains(&i) {
                common_len_divisors.push(i);
            }
        }

        // O(n) time and space
        let mut combined_str = str1.clone();
        combined_str.push_str(&str2);

        // O(n*sqrt(n)) = O(n^1.5) time
        // O(n) space
        // Loop starting from the largest common divisor.
        while let Some(i) = common_len_divisors.pop() {
            let str1_substr = &str1[..i];
            let str2_substr = &str2[..i];

            // If both substring isn't equal, we can skip.
            if str1_substr == str2_substr {
                // O(n) time and space
                // Multiply substring so it matches the original string length.
                // Compare if both are equal.
                if str1_substr.repeat(combined_str.len() / i) == combined_str {
                    return str1_substr.into();
                }
            }
        }

        "".into()
    }

    // O(n*log(n)) time
    // O(sqrt(n)) space
    fn find_divisors(n: usize) -> Vec<usize> {
        // O(sqrt(n)) space
        let mut result = Vec::with_capacity((n as f64).sqrt() as usize);

        result.push(1);
        result.push(n);

        // O(sqrt(n)) time
        for i in 2..n {
            let divided = n / i;

            // No need to evaluate further, we'll just get copies.
            if i > divided {
                break;
            }

            // If divisor pair found, push both.
            if n % i == 0 {
                result.push(i);
                if i != divided {
                    result.push(divided);
                }
            }
        }

        result.sort(); // O(n*log(n)) time worst-case
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(
            Solution::gcd_of_strings("ABCABC".to_string(), "ABC".to_string()),
            "ABC"
        );
    }

    #[test]
    fn test_2() {
        assert_eq!(
            Solution::gcd_of_strings("ABABAB".to_string(), "ABAB".to_string()),
            "AB"
        );
    }

    #[test]
    fn test_3() {
        assert_eq!(
            Solution::gcd_of_strings("LEET".to_string(), "CODE".to_string()),
            ""
        );
    }

    #[test]
    fn test_4() {
        assert_eq!(
            Solution::gcd_of_strings("AAAAAB".to_string(), "AAA".to_string()),
            ""
        );
    }
}
