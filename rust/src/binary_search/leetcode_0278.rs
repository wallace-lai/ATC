struct Solution;

impl Solution {
    // 不变量：l 的左边（不含l）全部为 true，r 的右边（不含r）全部为 false
    // 答案：可能落在 [l, r + 1]中，r + 1 表示全部为 false
    // 初始调用：l = 0, r = n - 1
    // 空区间条件：l > r
    fn partition_point_closed(&self, mut l: i32, mut r: i32) -> i32 {
        while l <= r {
            let m = l + (r - l) / 2;
            if !self.isBadVersion(m) {
                // 版本号 m 没有出错，则答案肯定 > m
                l = m + 1;
            } else {
                // 版本号 m 出错了，则答案肯定 <= m
                r = m - 1;
            }
        }
        l
    }

    // 法一：二分查找
    pub fn first_bad_version(&self, n: i32) -> i32 {
        Self::partition_point_closed(self, 1, n)
    }
}