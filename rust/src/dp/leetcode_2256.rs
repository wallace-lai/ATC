struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：前缀和
    // 时间复杂度：O(n)
    // 运行时间：7ms
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let v: Vec<i64> = nums.iter().map(|&x| x as i64).collect();
        let n = v.len();
        if n == 1 { return 0; }

        // 前缀和
        let mut pre = vec![0; n];
        pre[0] = v[0];
        for i in 1..n {
            pre[i] = v[i] + pre[i - 1];
        }

        let mut idx = 0;
        let mut abs = (v[0] - (pre[n - 1] - pre[0]) / (n as i64 - 1)).abs();
        for i in 1..n {
            let left = pre[i] / (i as i64 + 1);
            let right = if n - i - 1 == 0 { 0 } else { (pre[n - 1] - pre[i]) / (n as i64 - i as i64 - 1) };
            let tmp = (left - right).abs();
            if tmp < abs {
                idx = i;
                abs = tmp;
            }
        }

        idx as _
    }

    // 法二：前后缀分解
    // 时间复杂度：O(n)
    // 运行时间：1ms
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        let sum: i64 = nums.iter().map(|&x| x as i64).sum();

        let mut ans = 0;
        let mut pre: i64 = 0;
        let mut min_diff: i64 = i64::MAX;
        for i in 0..(n - 1) {
            pre += nums[i] as i64;
            let tmp: i64 = (pre / (i as i64 + 1) - (sum - pre) / (n as i64 - i as i64 - 1)).abs();
            if tmp < min_diff {
                min_diff = tmp;
                ans = i;
            }
        }

        // 特殊处理 i = n - 1 的情况
        let tmp: i64 = sum / n as i64;
        if tmp < min_diff {
            ans = n - 1;
        }

        ans as _
    }
}