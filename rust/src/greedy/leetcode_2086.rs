struct Solution;

impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let n = hamsters.len();
        let v: Vec<char> = hamsters.chars().collect();
        let mut ans = 0;
        let mut i = 0;

        while i < n {
            if v[i] == 'H' {
                if i + 1 < n && v[i + 1] == '.' {
                    ans += 1;
                    i += 2;
                } else if i >= 1 && v[i - 1] == '.' {
                    ans += 1;
                } else {
                    return -1;
                }
            }
            i += 1;
        }

        ans
    }
}