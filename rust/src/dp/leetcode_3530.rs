struct Solution;

impl Solution {
    // 法一：记忆化搜索
    // 思路：定义 dfs(S) 表示在已学习课程集合为 S 的情况下，学完
    // 剩余未学课程可以获得的最大利润。考虑下一门课程应该学哪个
    // 1. 枚举下一门要学习的课程为 j = 0,1,...,n-1，要求满足
    //      j 不属于 S 且 pre[j] 属于 S。其中 pre[j] 表示 j 的先修课程集合
    // 2. 要解决的问题变成：在已学课程集合为 S U {j} 的情况下，学完
    //      未学课程可以获得的最大利润，即 dfs(S U {j})
    pub fn max_profit(n: i32, edges: Vec<Vec<i32>>, score: Vec<i32>) -> i32 {
        let n = n as usize;

        if edges.is_empty() {
            let mut score = score;
            score.sort();
            let mut ans = 0;
            for i in 0..n {
                ans += score[i] * (i as i32 + 1);
            }
            return ans;
        }

        // 记录每个节点的先修课（直接前驱）
        let mut pre = vec![0usize; n];
        for e in &edges {
            pre[e[1] as usize] |= 1usize << e[0] as usize;
        }

        let mut memo = vec![0i32; 1usize << n];

        fn dfs(
            s: usize,
            n: usize,
            pre: &[usize],
            score: &[i32],
            memo: &mut [i32],
        ) -> i32 {
            if memo[s] != 0 {
                return memo[s];
            }
            let i = s.count_ones() as i32; // 已学课程数
            let mut res = 0i32;
            // 枚举还没学过的课程 j，且 j 的所有先修课都学完了
            for j in 0..n {
                if (s >> j & 1) == 0 && (s | pre[j]) == s {
                    let val = dfs(s | (1usize << j), n, pre, score, memo)
                        + score[j] * (i + 1);
                    if val > res {
                        res = val;
                    }
                }
            }
            memo[s] = res;
            res
        }

        dfs(0, n, &pre, &score, &mut memo)
    }
}