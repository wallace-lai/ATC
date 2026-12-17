struct Solution;

impl Solution {
    // 法一：前后缀分解
    pub fn longest_arithmetic(mut nums: Vec<i32>) -> i32 {
        
        fn get_pre(nums: &Vec<i32>) -> Vec<i32> {
            let n = nums.len();
            let mut pre = vec![0; n];
            pre[0] = 1;
            pre[1] = 2;
            for i in 2..n {
                if nums[i - 2] + nums[i] == nums[i - 1] * 2 {
                    pre[i] = pre[i - 1] + 1;
                } else {
                    pre[i] = 2;
                }
            }
            pre
        }

        let n = nums.len();
        let pre = get_pre(&nums);
        let mut ans = pre.iter().max().unwrap() + 1;
        if ans >= n as i32 { return n as i32; }

        nums.reverse();
        let mut suf = get_pre(&nums);
        nums.reverse();
        suf.reverse();

        for i in 1..(n - 1) {
            let d2 = nums[i + 1] - nums[i - 1];
            if d2 % 2 != 0 { continue; }

            let ok_left = i > 1 && nums[i - 1] - nums[i - 2] == d2 / 2;
            let ok_right = i + 2 < n && nums[i + 2] - nums[i + 1] == d2 / 2;

            if ok_left && ok_right {
                ans = ans.max(pre[i - 1] + 1 + suf[i + 1]);
            } else if ok_left {
                ans = ans.max(pre[i - 1] + 2);
            } else if ok_right {
                ans = ans.max(suf[i + 1] + 2);
            }
        }

        ans
    }
}
