struct Solution;

impl Solution {
    // 法一：贪心
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let (mut x1, mut x2) = (0, 0);
        let (mut ax1, mut ax2) = (0, 0);


        for &x in nums.iter() {
            let ax = x.abs();
            if ax > ax1 {
                x2 = x1;
                x1 = x;

                ax2 = ax1;
                ax1 = ax;
            } else if ax > ax2 {
                x2 = x;
                ax2 = ax;
            }
        }

        let ans = x1 as i64 * x2 as i64;
        if ans > 0 { ans * 100000 } else { ans * (-100000) }
    }
}