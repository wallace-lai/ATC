struct Solution;

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn lcm(a: i64, b: i64) -> i64 {
    a / gcd(a, b) * b
}

impl Solution {
    // 法一：二分查找
    pub fn nth_ugly_number(n: i32, a: i32, b: i32, c: i32) -> i32 {
        let (n, a, b, c) = (n as i64, a as i64, b as i64, c as i64);
        let lcm_ab = lcm(a, b);
        let lcm_ac = lcm(a, c);
        let lcm_bc = lcm(b, c);
        let lcm_abc = lcm(lcm_ab, c);

        let check = |x: i64| {
            x / a + x / b + x / c - 
            x / lcm_ab - x / lcm_ac - x / lcm_bc +
            x / lcm_abc >= n
        };

        let mut l: i64 = 0;
        let mut r: i64 = 2_000_000_000_i64.min(a.min(b).min(c) * n);
        while l + 1 < r {
            let m = l + (r - l) / 2;
            if check(m) {
                r = m;
            } else {
                l = m;
            }
        }

        r as _
    }
}