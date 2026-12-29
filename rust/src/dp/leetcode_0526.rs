struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：回溯
    // 运行时间：45ms
    pub fn count_arrangement(n: i32) -> i32 {

        fn backtrace(n: i32, idx: i32, vis: &mut Vec<bool>, ans: &mut i32) {
            if idx > n {
                *ans += 1;
                return;
            }

            // 从 1 到 n 中挑选一个还未被选择的数
            for i in 1..=n {
                let ui = i as usize;
                if !vis[ui] && (idx % i == 0 || i % idx == 0) {
                    vis[ui] = true;
                    backtrace(n, idx + 1, vis, ans);
                    vis[ui] = false;
                }
            }
        }

        // 标记 1 到 n 中的整数是否被使用过
        let mut vis = vec![false; n as usize + 1];
        let mut ans = 0;
        backtrace(n, 1, &mut vis, &mut ans);
        ans
    }

    #[cfg(any())]
    // 法二：记忆化搜索
    // 注意：题目限定 n 的值小于 16
    // 运行时间：2ms
    pub fn count_arrangement(n: i32) -> i32 {
        
        fn dfs(s: usize, n: i32, memo: &mut Vec<i32>) -> i32 {
            if s == (1 << n) - 1 {
                return 1;
            }
            if memo[s] != -1 {
                return memo[s];
            }

            let mut ans = 0;
            let i = s.count_ones() as i32 + 1;
            for j in 1..=n {
                if (s >> (j - 1) & 1) == 0 && (i % j == 0 || j % i == 0) {
                    ans += dfs(s | (1 << (j - 1)), n, memo);
                }
            }
            memo[s] = ans;

            ans
        }

        let mut memo = vec![-1; 1 << n];
        dfs(0, n, &mut memo)
    }

    // 法三：法二的递推版本
    pub fn count_arrangement(n: i32) -> i32 {
        let mut f = vec![0; 1 << n];
        f[0] = 1;
        for s in 1..f.len() {
            let i = s.count_ones() as i32;
            for j in 1..=n {
                if (s >> (j - 1) & 1) != 0 && (i % j == 0 || j % i == 0) {
                    f[s] += f[s ^ (1 << (j - 1))];
                }
            }
        }
        f[f.len() - 1]
    }
}