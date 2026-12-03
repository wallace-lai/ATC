struct Solution;

impl Solution {
    pub fn can_alice_win(n: i32) -> bool {
        match n {
            a if 1 <= a && a < 10 => false,
            b if 10 <= b && b < 19 => true,
            c if 19 <= c && c < 27 => false,
            d if 27 <= d && d < 34 => true,
            e if 34 <= e && e < 40 => false,
            f if 40 <= f && f < 45 => true,
            g if 45 <= g && g < 49 => false,
            h if 49 <= h && h <= 50 => true,
            _ => unreachable!(),
        }
    }
}