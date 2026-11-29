struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：降维 + Kadane算法
    // 时间复杂度：O(N^2M)
    // 空间复杂度：O(M)
    pub fn get_max_matrix(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        let n = matrix.len();
        let m = matrix[0].len();

        // 记录全局最优解的四个坐标
        let mut sum: i64 = i64::MIN;
        let (mut top, mut left, mut bottom, mut right) = (0, 0, 0, 0);

        for t in 0..n {
            // colsum随着 b 的增长而累加
            let mut colsum = vec![0i64; m];
            
            for b in t..n {
                // 把新的一行累加进 colsum
                for c in 0..m {
                    colsum[c] += matrix[b][c] as i64;
                }

                // 在 colsum 上运行 Kadance 算法，求行 [t..=b] 范围内的最大子数组和起止列
                let mut curr: i64 = 0;
                let mut beg = 0usize;

                for c in 0..m {
                    // 之前累加和对后续是负贡献，直接舍弃从当前列开始
                    if curr < 0 {
                        curr = 0;
                        beg = c;
                    }
                    curr += colsum[c];

                    // 如果找到了更大的和，需更新坐标
                    if curr > sum {
                        sum = curr;
                        top = t;
                        left = beg;
                        bottom = b;
                        right = c;
                    }
                }
            }
        }

        vec![top as _, left as _, bottom as _, right as _]
    }

    // 法二：二维前缀和 + 动态规划
    pub fn get_max_matrix(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        let n = matrix.len();
        let m = matrix[0].len();

        // 二维前缀和 pre[i][j] = 原矩阵前 i 行前 j 列的元素和
        // 大小为 (n + 1) x (m + 1)，第 0 行/列 全为 0，方便处理边界
        let mut pre = vec![vec![0i64; m + 1]; n + 1];
        for i in 0..n {
            for j in 0..m {
                pre[i + 1][j + 1] = matrix[i][j] as i64
                    + pre[i][j + 1]
                    + pre[i + 1][j]
                    - pre[i][j];
            }
        }

        let mut sum: i64 = i64::MIN;
        let (mut top, mut left, mut bottom, mut right) = (0, 0, 0, 0);

        for t in 0..n {
            for b in t..n {
                let mut cur: i64 = 0;
                let mut beg = 0usize;

                for c in 0..m {
                    // 用前缀和在 O(1) 内求出 t..=b 行所在第 c 列的和
                    let colsum = pre[b + 1][c + 1]
                        - pre[t][c + 1]
                        - pre[b + 1][c]
                        + pre[t][c];

                    if cur < 0 {
                        cur = 0;
                        beg = c;
                    }
                    cur += colsum;

                    if cur > sum {
                        sum = cur;
                        top = t;
                        left = beg;
                        bottom = b;
                        right = c;
                    }
                }
            }
        }

        vec![top as _, left as _, bottom as _, right as _]
    }
}