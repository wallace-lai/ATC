struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：深度优先搜索
    // 改进空间：
    // 1. 包含了大量的函数递归，性能差
    // 运行时间：16ms
    pub fn find_farmland(mut land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        // 格子大小：m行n列
        let m = land.len();
        let n = land[0].len();

        fn dfs(g: &mut Vec<Vec<i32>>, m: usize, n: usize, x: i32, y: i32, p: &mut Vec<i32>) {
            // 越界
            if x < 0 || x >= m as i32 || y < 0 || y >= n as i32 {
                return;
            }

            // 遇到森林，非土地
            let (ux, uy) = (x as usize, y as usize);
            if g[ux][uy] == 0 {
                return;
            }

            // 标记已访问，并更新右下角坐标
            g[ux][uy] = 0;
            if (x, y) > (p[2], p[3]) {
                p[2] = x;
                p[3] = y;
            }

            // 向四周扩展
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                dfs(g, m, n, x + dx, y + dy, p);
            }
        }

        let mut p: Vec<i32> = vec![0; 4];
        let mut ans = Vec::new();

        for i in 0..m {
            for j in 0..n {
                if land[i][j] == 1 {
                    p[0] = i as i32;
                    p[1] = j as i32;
                    p[2] = 0;
                    p[3] = 0;

                    dfs(&mut land, m, n, i as i32, j as i32, &mut p);

                    ans.push(p.clone());
                }
            }
        }

        ans
    }

    // 法二：贪心
    // 思路：找到左上角后，贪心地找右下角
    // 运行时间：3ms
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let m = land.len();
        let n = land[0].len();

        let mut ans = Vec::new();
        for (i, row) in land.iter().enumerate() {
            for (j, &x) in row.iter().enumerate() {
                // 左上角条件：x == 1 && 左边和上边的格子必须都是0
                if x == 0 || j > 0 && row[j - 1] > 0 || i > 0 && land[i - 1][j] > 0 {
                    continue;
                }

                // 贪心找右下角
                let mut r = i;
                while r + 1 < m && land[r + 1][j] > 0 {
                    r += 1;
                }
                
                let mut c = j;
                while c + 1 < n && row[c + 1] > 0 {
                    c += 1;
                }

                ans.push(vec![i as i32, j as i32, r as i32, c as i32]);
            }
        }

        ans
    }
}