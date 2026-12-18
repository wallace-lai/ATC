struct Solution;

impl Solution {
    pub fn minimum_cost(nums: Vec<i32>, cost: Vec<i32>, k: i32) -> i64 {
        let n = nums.len();
        let mut s = vec![0i32; n + 1];
        for i in 0..n {
            s[i + 1] = s[i] + cost[i];
        }

        let mut f = vec![i64::MAX; n + 1];
        f[0] = 0;
        let mut sum_num = 0i32;
        for i in 1..=n {
            sum_num += nums[i - 1];
            for j in 0..i {
                let candidate = f[j]
                    + sum_num as i64 * (s[i] - s[j]) as i64
                    + k as i64 * (s[n] - s[j]) as i64;
                if candidate < f[i] {
                    f[i] = candidate;
                }
            }
        }
        f[n]
    }
}