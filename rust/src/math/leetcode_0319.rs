struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：暴力枚举
    // 时间复杂度：O(n^2)
    // 超时，通过 27/35 个用例
    pub fn bulb_switch(n: i32) -> i32 {
        let mut ans = n;
        for i in 1..=n {
            let mut tmp = 0;
            for j in 1..=n {
                if i % j == 0 {
                    tmp += 1;
                }
            }
            if tmp % 2 == 0 { ans -= 1; }
        }
        ans
    }

    // 法二：数学
    // 思路：由于灯泡一开始处于关闭状态，所以只有切换奇数次，才能是亮着的状态
    // 1. 问题等价于 [1, n] 中有多少个整数有奇数个因子
    // 2. 对于整数 i ，如果它有因子 d，那么它也有因子 i / d
    // 3. 如果 i 是完全平方数，那么 sqrt(i) 只能和它自己配对，所以有奇数个因子
    // 4. 设完全平方数为 k^2，由 1 <= k^2 <= n 解得 1 <= k <= sqrt(n)
    // 5. 这样的 k 有 ceil(sqrt(n)) 个
    pub fn bulb_switch(n: i32) -> i32 {
        n.isqrt()
    }
}