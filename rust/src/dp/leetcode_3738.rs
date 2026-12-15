struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：动态规划
    // 答案错误，在遇到用例 [1, 5, -10, 5] 时输出错误答案 3，正确答案为4
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n == 1 { return 1; }
        let mut ans = 0;

        // dp[i] 为以 nums[i] 结尾的最长非递减子数组的长度和起始位置
        let mut dp = vec![(0, 0); n];
        dp[0] = (1, 0);
        for i in 1..n {
            if nums[i] >= nums[i - 1] {
                dp[i] = (dp[i - 1].0 + 1, dp[i - 1].1);
            } else {
                dp[i] = (1, i);
            }
            ans = ans.max(dp[i].0 + if dp[i].1 == 0 && i == n - 1 { 0 } else { 1 });
        }

        ans
    }

    // 法二：前后缀分解
    // 思路：枚举被替换的元素是 nums[i]
    // 1. 以 nums[i - 1] 结尾的最长非递减子数组的长度，记作 pre[i - 1]
    // 2. 以 nums[i + 1] 开头的最长非递减子数组的长度，记作 suf[i + 1]
    // - 如果 nums[i - 1] <= nums[i + 1]，则长度为 pre[i - 1] + 1 + suf[i + 1]
    // - 或者将 nums[i] 替换成 nums[i - 1]，则长度为 pre[i - 1] + 1
    // - 或者将 nums[i] 替换成 nums[i + 1]，则长度为 suf[i + 1] + 1
    // 取上述三种情况中的最大值即可
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let n = nums.len();
        if n == 1 { return 1; }
        let mut ans = 2;

        let mut suf = vec![0; n];
        suf[n - 1] = 1;
        for i in (1..(n - 1)).rev() {
            if nums[i] <= nums[i + 1] {
                suf[i] = suf[i + 1] + 1;
                ans = ans.max(suf[i] + 1);
            } else {
                suf[i] = 1;
            }
        }

        let mut pre = 1;
        for i in 1..(n - 1) {
            if nums[i - 1] <= nums[i + 1] {
                ans = ans.max(pre + 1 + suf[i + 1]);
            }
            if nums[i - 1] <= nums[i] {
                pre += 1;
                ans = ans.max(pre + 1);
            } else {
                pre = 1;
            }
        }

        ans
    }

    // 法三：分组循环

    // 法四：状态机 DP
    
}