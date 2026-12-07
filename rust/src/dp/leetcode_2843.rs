struct Solution;

impl Solution {
    // 法一：暴力枚举
    pub fn count_symmetric_integers(low: i32, high: i32) -> i32 {
        let mut v = vec![0; 8];
        let mut ans = 0;
        
        for mut i in low..=high {
            v.clear();
            while i > 0 {
                v.push(i % 10);
                i /= 10;
            }
            if v.len() & 1 == 1 { continue; }

            let head = &v[0..v.len() / 2];
            let tail = &v[v.len() / 2..];
            let head_sum: i32 = head.iter().sum();
            let tail_sum: i32 = tail.iter().sum();
            if head_sum == tail_sum {
                ans += 1;
            }
        }

        ans
    }
}