struct Solution;

#[cfg(any())]
// 法一：记忆化搜索
impl Solution {
    fn solve(grid: &Vec<Vec<i32>>) -> i32 {
        // 格子大小：m行n列
        let m = grid.len();
        let n = grid[0].len();
        let mut memo = vec![vec![0; n]; m];

        fn dfs(g: &Vec<Vec<i32>>, m: usize, n: usize, memo: &mut Vec<Vec<i32>>, i: i32, j: i32) -> i32 {
            if i == m as i32 || j < 0 || j == n as i32 { return 0; }

            let (ui, uj) = (i as usize, j as usize);
            if g[ui][uj] == 0 { return 0; }
            if memo[ui][uj] != 0 { return memo[ui][uj]; }

            memo[ui][uj] = dfs(g, m, n, memo, i + 1, j - 1)
                .min(dfs(g, m, n, memo, i + 1, j))
                .min(dfs(g, m, n, memo, i + 1, j + 1))
                + 1;

            memo[ui][uj]
        }

        let mut ans = 0;
        for i in 0..m {
            for j in 0..n {
                let h = dfs(&grid, m, n, &mut memo, i as i32, j as i32);
                ans += std::cmp::max(h - 1, 0);
            }
        }

        ans
    }

    pub fn count_pyramids(mut grid: Vec<Vec<i32>>) -> i32 {
        let mut ans = Self::solve(&grid);
        grid.reverse();
        ans += Self::solve(&grid);
        ans
    }
}

// 法二：法一的递推版本
impl Solution {
    fn solve(grid: &Vec<Vec<i32>>) -> i32 {
        let m = grid.len();
        let n = grid[0].len();
        // f[i][j+1] 表示顶端在 (i, j) 的正金字塔的最大高度
        // 当 grid[i][j] > 0 时有：
        // f[i][j + 1] = min(f[i + 1][j], f[i + 1][j + 1], f[i + 1][j + 2]) + 1
        let mut f = vec![vec![0; n + 2]; m + 1];

        let mut ans = 0;
        for i in (0..m).rev() {
            for j in 0..n {
                if grid[i][j] > 0 {
                    f[i][j + 1] = f[i + 1][j]
                        .min(f[i + 1][j + 1])
                        .min(f[i + 1][j + 2])
                        + 1;
                    ans += f[i][j + 1] - 1;
                }
            }
        }

        ans
    }

    pub fn count_pyramids(mut grid: Vec<Vec<i32>>) -> i32 {
        let mut ans = Self::solve(&grid);
        grid.reverse();
        ans += Self::solve(&grid);
        ans
    }
}