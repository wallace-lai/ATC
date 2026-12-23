struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：暴力枚举
    // 时间复杂度：O(n^2)
    // 超时，通过 66/77 个测试用例
    pub fn appeal_sum(s: String) -> i64 {
        let b = s.as_bytes();
        let n = b.len();
        let mut ans = 0;

        for start in 0..n {
            let mut mask = 0usize;
            for i in start..n {
                let idx = (b[i] - b'a') as usize;
                mask |= 1usize << idx;
                ans += mask.count_ones() as i64;
            }
        }

        ans
    }
}

/// 法二：贡献法
/// 考虑每个s[i]对答案的贡献，以 s = abbca 为例：
/// 1. s[0] = a，在子串 a ab abb abbc 中只出现一次，在 abbca 中出现两次。
/// 为了避免重复统计，人为规定只考虑第一个字母的贡献；
/// 
/// 2. s[1] = b对答案的贡献，等于包含 s[1] 的子串个数。左端点为 0, 1，右端点
/// 为 1 2 3 4 的子串都包含 s[1]，这样的子串有 2 * 4 = 8 个
/// 
/// 3. s[2] = b对答案的贡献，等于包含 s[2] 但不包含 s[1]的子串个数。这些子串
/// 左端点是 2，右端点为 2 3 4，这样的子串有 1 * 3 = 3 个
/// 
/// 4. s[3] = c对答案的贡献，等于包含s[3]的子串个数。左端点为 0 1 2 3，右端点
/// 为 3 4。这样的子串有 4 * 2 = 8 个
/// 
/// 5. s[4] = a对答案的贡献，等于包含s[4]但不包含s[0]的子串个数，这些子串左端点
/// 为 1 2 3 4，右端点为 4。这样的子串有 4 * 1 = 4 个
/// 
/// 6. 总计为 5 + 8 + 3 + 8 + 4 = 28 个
/// 
/// 设 s[i] 上一次出现的下标为 last[s[i]]，如果不存在则为 -1。子串端点可以从
/// last[s[i]] + 1 到 i，这里有 i - last[s[i]] 个；子串的右端点可以从 i 到
/// n - 1个，这里有 n - i 个。根据乘法原理，s[i] 对答案的贡献为
/// (i - last[s[i]]) * (n - i)
/// 
impl Solution {
    // 法二：贡献法
    // 时间复杂度：O(n)
    pub fn appeal_sum(s: String) -> i64 {
        let b = s.as_bytes();
        let n = b.len();
        let mut ans = 0;

        let mut last = [-1; 26];
        for i in 0..n {
            let idx = (b[i] - b'a') as usize;
            ans += (i as i32 - last[idx]) as i64 * (n - i) as i64;
            last[idx] = i as i32;
        }

        ans
    }
}

// 法三：增量法【TODO】