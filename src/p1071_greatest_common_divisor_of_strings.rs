// https://leetcode.com/problems/greatest-common-divisor-of-strings/description/

pub struct Solution;

impl Solution {
    // O(n^2)
    pub fn gcd_of_strings(str1: String, str2: String) -> String {
        let str1_len_divisors = Solution::find_divisors(str1.len());
        let str2_len_divisors = Solution::find_divisors(str2.len());

        let mut common_len_divisors = Vec::new();

        // O(n^2)
        for i in str1_len_divisors {
            if str2_len_divisors.contains(&i) {
                common_len_divisors.push(i);
            }
        }

        // O(n)
        let mut combined_str = str1.clone();
        combined_str.push_str(&str2);
        let combined_str_len = combined_str.len();

        // O(n^2)
        // Loop starting from the largest common divisor.
        while let Some(i) = common_len_divisors.pop() {
            let str1_substr = &str1[..i];
            let str2_substr = &str2[..i];

            // If both substring isn't equal, we can skip.
            if str1_substr == str2_substr {
                // Multiply substring so it matches the original string length.
                // Compare if both are equal.
                if str1_substr.repeat(combined_str_len / i) == combined_str {
                    return str1_substr.into();
                }
            }
        }

        "".into()
    }

    // O(n*log(n))
    fn find_divisors(n: usize) -> Vec<usize> {
        let mut result = Vec::with_capacity(n / 2);

        result.push(1);
        result.push(n);

        // O(n)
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

        result.sort(); // O(n*log(n)) worst-case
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
