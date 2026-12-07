struct Solution;

impl Solution {
    pub fn smallest_number(n: i32) -> i32 {
        // 题目保证 n 为正整数，不为0
        let n = n as u32;
        let ans = (1u32 << (32 - n.leading_zeros())) - 1;
        ans as i32
    }
}