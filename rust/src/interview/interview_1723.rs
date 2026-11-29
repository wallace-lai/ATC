struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：动态规划（右/下连续黑边） + 左上角枚举
    pub fn find_square(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        let n = matrix.len();
        if n == 0 { return vec![]; }

        // right[i][j]：从 [i][j] 向右的连续黑像素数
        // down[i][j]：从 [i][j]  向下的连续黑像素数
        let mut right = vec![vec![0usize; n]; n];
        let mut down = vec![vec![0usize; n]; n];
        for i in (0..n).rev() {
            for j in (0..n).rev() {
                if matrix[i][j] == 0 {
                    right[i][j] = 1 + if j + 1 < n { right[i][j + 1] } else { 0 };
                    down[i][j] = 1 + if i + 1 < n { down[i + 1][j] } else { 0 };
                }
            }
        }

        let mut best_size = 0;
        let mut best_r = 0;
        let mut best_c = 0;

        // 按照 (i, j) 的字典序遍历，只接受更大边长，先到先得就满足 r, c 最小
        for i in 0..n {
            for j in 0..n {
                let max_k = right[i][j].min(down[i][j]);
                // 只考虑比当前最优更大的边长，同时从大到小尝试
                for k in (best_size + 1..=max_k).rev() {
                    if down[i][j + k - 1] >= k && right[i + k - 1][j] >= k {
                        best_size = k;
                        best_r = i;
                        best_c = j;
                        break;
                    }
                }
            }
        }

        if best_size == 0 {
            vec![]
        } else {
            vec![best_r as _, best_c as _, best_size as _]
        }
    }
    
    // 法二：前缀和 + 按边长从大到小枚举
    pub fn find_square(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        let n = matrix.len();
        if n == 0 { return vec![]; }

        // row_pref[i][j] = 第 i 行前 j 个格子的黑色数
        // col_pref[j][i] = 第 j 列前 i 个格子的黑色数
        let mut row_pref = vec![vec![0usize; n + 1]; n];
        let mut col_pref = vec![vec![0usize; n + 1]; n];
        for i in 0..n {
            for j in 0..n {
                let b = (matrix[i][j] == 0) as usize;
                row_pref[i][j + 1] = row_pref[i][j] + b;
                col_pref[j][i + 1] = col_pref[j][i] + b;
            }
        }

        // 边长从大到小枚举；内层按照 (i, j) 字典序遍历
        // 找到第一个合法的方阵就是题目要求的答案
        for k in (1..=n).rev() {
            for i in 0..=n - k {
                for j in 0..=n - k {
                    // 上边：第 i 行 [j, j+k)
                    if row_pref[i][j + k] - row_pref[i][j] != k {
                        continue;
                    }
                    // 下边：第 i+k-1 行 [j, j+k)
                    if row_pref[i + k - 1][j + k] - row_pref[i + k - 1][j] != k {
                        continue;
                    }
                    // 左边：第 j 列 [i, i+k)
                    if col_pref[j][i + k] - col_pref[j][i] != k {
                        continue;
                    }
                    // 右边：第 j+k-1 列 [i, i+k)
                    if col_pref[j + k - 1][i + k] - col_pref[j + k - 1][i] != k {
                        continue;
                    }
                    return vec![i as i32, j as i32, k as i32];
                }
            }
        }

        vec![]
    }
}