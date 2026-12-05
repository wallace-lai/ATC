struct Solution;

impl Solution {
    pub fn alternate_digit_sum(mut n: i32) -> i32 {
        let mut stk = Vec::with_capacity(16);
        while n > 0 {
            stk.push(n % 10);
            n /= 10;
        }

        let mut ans = 0;
        let mut sign = 1;
        while !stk.is_empty() {
            let top = stk.pop().unwrap();
            ans += sign * top;
            sign = if sign > 0 { -1 } else { 1 };
        }

        ans
    }
}