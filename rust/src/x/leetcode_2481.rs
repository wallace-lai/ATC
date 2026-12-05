struct Solution;

impl Solution {
    pub fn number_of_cuts(n: i32) -> i32 {
        match n {
            1 => 0,
            a if a % 2 == 1 => a,
            b if b % 2 == 0 => b / 2,
            _ => unreachable!(),
        }
    }
}