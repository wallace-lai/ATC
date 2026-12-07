struct Solution;

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn lcm(a: i64, b: i64) -> i64 {
    a / gcd(a, b) * b
}

/// 法一：二分查找
/// 
/// 上界：min(a, b) * n —— 一个肯定足够大的数
/// 上界的思路非常直观。我们考虑一个只由 min(a, b) 的倍数构成的序列：
/// min(a, b), 2 * min(a, b), 3 * min(a, b), ...
/// 这个序列里的每一个数，都因为能被 min(a, b) 整除（而 min(a, b) 本身就是 a 或 b 中的一个），
/// 所以它们必然都是“神奇数字”。这个序列的第 n 项就是 n * min(a, b)。
/// 这意味着，在 n * min(a, b) 这个位置，我们已经至少找到了 n 个神奇数字。
/// 因此，第 n 个神奇数字绝对不可能超过 n * min(a, b)。
/// 所以，min(a, b) * n 是一个安全、可靠的上界。
/// 
/// 下界：min(a, b) + n - 2 —— 一个“肯定不够大”的数
/// 下界的推导需要稍微绕个弯，它基于一个简单的事实：每增加1，最多只会多产生一个神奇数字。
/// 第一个神奇数字是 min(a, b)：这是所有可能的神奇数字中最小的一个。
/// 第n个神奇数字的最小可能值：从 min(a, b) 开始，要得到第 n 个神奇数字，
/// 数值上至少需要增加 n-1。因此，第 n 个神奇数字至少是 min(a, b) + (n - 1)。
/// 为什么下界是 +n-2 而不是 +n-1？：这正是为了配合开区间的二分写法。既然第 n 个
/// 神奇数字至少是 min(a, b) + n - 1，那么 min(a, b) + n - 2 就严格小于目标值。
/// 把它作为开区间的左端点，可以确保搜索范围从一个“肯定不满足条件”的位置开始，逻辑上是严谨的。
/// 这个下界其实是一个优化项。你完全可以直接用 min(a, b) 作为下界，逻辑上也是成立的，
/// 但 min(a, b) + n - 2 这个更紧的边界能有效缩小搜索范围，减少二分迭代的次数。

impl Solution {
    pub fn nth_magical_number(n: i32, a: i32, b: i32) -> i32 {
        let (n, a, b) = (n as i64, a as i64, b as i64);
        const MOD: i64 = 1_000_000_007;
        let lcm = lcm(a, b);
        let mut l = a.min(b) + n - 2;
        let mut r = a.min(b) * n;

        while l + 1 < r {
            let mid = l + (r - l) / 2;
            if mid / a + mid / b - mid / lcm >= n {
                r = mid;
            } else {
                l = mid;
            }
        }

        (r % MOD) as _
    }
}