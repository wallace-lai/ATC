struct Solution;

impl Solution {
    // 法一：前后缀分解
    pub fn can_make_subsequence(s: String, t: String) -> bool {
        let n = s.len();
        let m = t.len();
        let sb = s.as_bytes();
        let tb = t.as_bytes();

        // 定义 s[suf[i]..] 是 t[i..] 的子序列
        let mut suf = vec![0; m + 1];
        suf[m] = n;
        let mut j = n;
        for i in (0..m).rev() {
            if sb[j - 1] == tb[i] {
                j -= 1;
                if j == 0 {
                    // s 已经是 t 的子序列
                    return true;
                }
            }
            suf[i] = j;
        }

        let mut pre: i32 = -1;
        for i in 0..m {
            // 此时 s[..pre + 1] 是 t[..i] 的子序列
            if pre + 2 == suf[i + 1] as i32 {
                return true;
            }
            if sb[(pre + 1) as usize] == tb[i] {
                pre += 1;
            }
        }

        false
    }
}