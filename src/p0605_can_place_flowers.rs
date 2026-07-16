// https://leetcode.com/problems/can-place-flowers/description/

pub struct Solution;

impl Solution {
    // O(n) time and space
    // There is a way to do this with O(1) space without new Vec.
    // But there will be many edge cases we have to catch.
    pub fn can_place_flowers(flowerbed: Vec<i32>, n: i32) -> bool {
        if n == 0 {
            return true;
        }

        // O(n) time and space
        let mut extended_flowerbed = Vec::with_capacity(flowerbed.len() + 2);
        extended_flowerbed.push(1);
        extended_flowerbed.push(0);
        extended_flowerbed.extend(flowerbed);
        extended_flowerbed.push(0);

        let mut can_plant = 0;
        let mut consecutive_zero = 0;

        // O(n) time
        while let Some(i) = extended_flowerbed.pop() {
            if i == 0 {
                consecutive_zero += 1;
            } else {
                can_plant += (consecutive_zero - 1) / 2;
                consecutive_zero = 0;
            }
            if can_plant >= n {
                return true;
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(Solution::can_place_flowers(vec![1, 0, 0, 0, 1], 1), true);
    }

    #[test]
    fn test_2() {
        assert_eq!(Solution::can_place_flowers(vec![1, 0, 0, 0, 1], 2), false);
    }

    #[test]
    fn test_3() {
        assert_eq!(Solution::can_place_flowers(vec![0, 0, 1, 0, 1], 1), true);
    }

    #[test]
    fn test_4() {
        assert_eq!(
            Solution::can_place_flowers(vec![1, 0, 1, 0, 1, 0, 1], 0),
            true
        );
    }

    #[test]
    fn test_5() {
        assert_eq!(Solution::can_place_flowers(vec![1], 1), false);
    }
}
