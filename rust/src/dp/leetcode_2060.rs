struct Solution;

impl Solution {
    pub fn possibly_equals(s1: String, s2: String) -> bool {
        const WIDTH: usize = 1999; // BIAS * 2 + 1

        let s1 = s1.as_bytes();
        let s2 = s2.as_bytes();
        let n = s1.len();
        let m = s2.len();

        let mut vis = vec![vec![vec![false; WIDTH]; m + 1]; n + 1];

        fn dfs(
            i: usize,
            j: usize,
            d: i32,
            s1: &[u8],
            s2: &[u8],
            vis: &mut Vec<Vec<Vec<bool>>>,
        ) -> bool {
            const BIAS: i32 = 999;

            let n = s1.len();
            let m = s2.len();

            if i == n && j == m {
                return d == 0;
            }

            let idx = (d + BIAS) as usize;
            if vis[i][j][idx] {
                // 之前访问 (i,j,d) 的时候没有返回 true，那么重复递归也不会返回 true
                return false;
            }
            vis[i][j][idx] = true;

            // 展开 s1 的数字
            if i < n && s1[i].is_ascii_digit() {
                let mut x = 0;
                let mut k = i;
                while k < n && s1[k].is_ascii_digit() {
                    x = x * 10 + (s1[k] - b'0') as i32;
                    if dfs(k + 1, j, d + x, s1, s2, vis) {
                        return true;
                    }
                    k += 1;
                }
                return false; // 所有展开方式都无法匹配
            }

            // 展开 s2 的数字
            if j < m && s2[j].is_ascii_digit() {
                let mut x = 0;
                let mut k = j;
                while k < m && s2[k].is_ascii_digit() {
                    x = x * 10 + (s2[k] - b'0') as i32;
                    if dfs(i, k + 1, d - x, s1, s2, vis) {
                        return true;
                    }
                    k += 1;
                }
                return false; // 所有展开方式都无法匹配
            }

            // 现在 s1[i] 和 s2[j] 都是字母
            if d < 0 {
                // s2 的一个问号与字母 s1[i] 匹配
                return i < n && dfs(i + 1, j, d + 1, s1, s2, vis);
            }
            if d > 0 {
                // s1 的一个问号与字母 s2[j] 匹配
                return j < m && dfs(i, j + 1, d - 1, s1, s2, vis);
            }

            // 如果一个是字母另一个下标越界，或者两个字母不相等，那么匹配失败，否则继续匹配
            i < n
                && j < m
                && s1[i] == s2[j]
                && dfs(i + 1, j + 1, 0, s1, s2, vis)
        }

        dfs(0, 0, 0, s1, s2, &mut vis)
    }
}