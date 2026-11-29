struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：预处理
    // 时间复杂度：O(n)
    // 空间复杂度：O(n)
    pub fn trap(height: Vec<i32>) -> i32 {
        let n = height.len();
        if n == 0 { return 0; }

        // left_max[i] 表示 height[0..=i] 中的最大值
        // right_max[i] 表示 height[i..=n-1] 中的最大值
        let mut left_max = vec![0; n];
        let mut right_max = vec![0; n];

        left_max[0] = height[0];
        for i in 1..n {
            left_max[i] = left_max[i - 1].max(height[i]);
        }

        right_max[n - 1] = height[n - 1];
        for i in (0..n - 1).rev() {
            right_max[i] = right_max[i + 1].max(height[i]);
        }

        let mut ans = 0;
        for i in 0..n {
            ans += left_max[i].min(right_max[i]) - height[i];
        }
        ans
    }

    #[cfg(any())]
    // 法二：双指针
    // 时间复杂度：O(n)
    // 空间复杂度：O(1)
    pub fn trap(height: Vec<i32>) -> i32 {
        // 维护 left、right 两个指针和 left_max、right_max两个变量
        // 如果 height[left] < height[right]，则 left 位置的水量一定由 left_max 决定，
        // 此时：
        // 1. 如果 height[left] >= left_max，更新 left_max
        // 2. 否则 ans += left_max - height[left]
        // 3. left += 1
        // 反之对称处理 right 一侧
        let n = height.len();
        if n == 0 { return 0; }

        let (mut left, mut right) = (0, n - 1);
        let (mut left_max, mut right_max) = (0, 0);
        let mut ans = 0;

        while left < right {
            // 较矮的一侧决定了该侧指针位置的水量
            if height[left] < height[right] {
                if height[left] >= left_max {
                    left_max = height[left];
                } else {
                    ans += left_max - height[left];
                }
                left += 1;
            } else {
                if height[right] >= right_max {
                    right_max = height[right];
                } else {
                    ans += right_max - height[right];
                }
                right -= 1;
            }
        }

        ans
    }

    // 法三：单调栈
    // 时间复杂度：O(n)
    // 空间复杂度：O(n)
    pub fn trap(height: Vec<i32>) -> i32 {
        let mut ans = 0;
        let mut stk: Vec<usize> = Vec::new();

        for i in 0..height.len() {
            while let Some(&top) = stk.last() {
                if height[i] <= height[top] { break; }
                let mid = stk.pop().unwrap();
                if let Some(&left) = stk.last() {
                    let h = height[left].min(height[i]) - height[mid];
                    let w = (i - left - 1) as i32;
                    ans += h * w;
                }
            }
            stk.push(i);
        }

        ans
    }
}