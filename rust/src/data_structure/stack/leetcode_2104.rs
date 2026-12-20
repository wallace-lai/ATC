struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：暴力枚举
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let n = nums.len();
        let mut ans = 0i64;

        for l in 0..n {
            let mut min = nums[l];
            let mut max = nums[l];
            for r in (l + 1)..n {
                if nums[r] > max {
                    max = nums[r];
                } else if nums[r] < min {
                    min = nums[r];
                }
                ans += max as i64 - min as i64;
            }
        }

        ans
    }

    // 法二：单调栈
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        // left[i] 为 nums[i] 左侧严格大于它的最近元素的位置
        // right[i] 为 nums[i] 右侧大于等于它的最近元素的位置
        // 假设以 nums[i] 为最大值的子数组为 nums[l..r]，则有
        // 1. left[i] < l <= i
        // 2. i <= r < right[i]
        // 所以 nums[i] 可以作为最大值出现在 
        // k = (i - left[i]) * (right[i] - i) 个子数组中
        // 其对于答案产生的贡献为 k * nums[i]
        // 最小值的做法同理，只不过贡献为负数
        // 累加所有的贡献就是答案

        fn solve(nums: &[i64]) -> i64 {
            let n = nums.len();
            // left[i] 为 i 左侧严格大于 nums[i] 的最近元素位置，不存在时为 -1
            let mut left = vec![0isize; n];
            // right[i] 为 i 右侧大于等于 nums[i] 的最近元素位置，不存在时为 -1
            let mut right = vec![n as isize; n];
            // 单调栈，底层哨兵为 -1
            let mut stk: Vec<isize> = vec![-1];

            for (i, &v) in nums.iter().enumerate() {
                let i = i as isize;
                // 栈顶元素对应的值 <= 当前值，则栈顶元素的右侧边界确定为 i
                while stk.len() > 1 && nums[stk[stk.len() - 1] as usize] <= v {
                    right[stk[stk.len() - 1] as usize] = i;
                    stk.pop();
                }
                // 左侧严格大于当前值的最近位置
                left[i as usize] = stk[stk.len() - 1];
                stk.push(i);
            }

            let mut ans = 0i64;
            for (i, &v) in nums.iter().enumerate() {
                let i = i as isize;
                ans += (i - left[i as usize]) as i64
                    * (right[i as usize] - i) as i64
                    * v;
            }

            ans
        }

        let mut slice: Vec<i64> = nums.iter().map(|v| *v as i64).collect();
        let ans = solve(&slice);
        // 小技巧：所有元素取反后算的就是最小值的贡献
        for v in slice.iter_mut() {
            *v = -*v;
        }
        ans + solve(&slice)
    }
}