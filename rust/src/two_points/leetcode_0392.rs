struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：双指针
    // s是否为t的子序列
    pub fn is_subsequence(s: String, t: String) -> bool {
        let slen = s.len();
        let tlen = t.len();
        let mut i = 0;
        let mut j = 0;

        while i < slen && j < tlen {
            if s.as_bytes()[i] == t.as_bytes()[j] {
                i += 1;
            }

            j += 1;
        }

        i == slen
    }

    #[cfg(any())]
    // 法二：法一的另一种写法
    pub fn is_subsequence(s: String, t: String) -> bool {
        if s.is_empty() { return true; }

        let mut i = 0;
        for &c in t.as_bytes().iter() {
            if s.as_bytes()[i] == c {
                i += 1;
                if i == s.len() {
                    return true;
                }
            }
        }

        false
    }

    // 法三：动态规划
    pub fn is_subsequence(s: String, t: String) -> bool {
        let sb = s.as_bytes();
        let tb = t.as_bytes();
        let tn = tb.len();

        // 定义 next[i][c] 表示 t 中下标 >= i 的最近字母 c 的下标
        // 如果 t[i] = c，那么 next[i][c] = i
        // 如果 t[i] != c，那么 next[i][c] = next[i + 1][c]
        // 初始值：t[n][c] = n
        let mut next = vec![[0usize; 26]; tn + 1];
        next[tn] = [tn; 26];
        for i in (0..tn).rev() {
            next[i] = next[i + 1];
            next[i][(tb[i] - b'a') as usize] = i;
        }

        let mut i = 0;
        for &c in sb.iter() {
            i = next[i][(c - b'a') as usize];
            if i == tn {
                // c 不在 t 中，说明 s 不是 t 的子序列
                return false;
            }
            i += 1;
        }

        true
    }
}