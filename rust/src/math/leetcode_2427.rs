struct Solution;

impl Solution {
    pub fn common_factors(a: i32, b: i32) -> i32 {
        
        fn gcd(mut a: i32, mut b: i32) -> i32 {
            while b != 0 {
                let r = a % b;
                a = b;
                b = r;
            }
            a
        }

        fn divisors(n: i32, ans: &mut i32) {
            let mut d = 1;
            loop {
                let d2 = d * d;
                if d2 > n { break; }
                if n % d == 0 {
                    *ans += 1;
                    if d2 < n {
                        *ans += 1;
                    }
                }
                d += 1;
            }
        }

        let mut ans = 0;
        divisors(gcd(a, b), &mut ans);
        ans
    }
}
