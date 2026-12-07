struct Solution;

impl Solution {
    // 法一：固定大小滑动窗口
    pub fn find_anagrams(s: String, p: String) -> Vec<i32> {
        let sb = s.as_bytes();
        let pb = p.as_bytes();
        let slen = s.len();
        let plen = p.len();
        if slen < plen { return vec![]; }

        let mut ans = vec![];
        let mut scount = [0u32; 26];
        let mut pcount = [0u32; 26];

        // 前 k 个字符
        for i in 0..plen {
            scount[(sb[i] - b'a') as usize] += 1;
            pcount[(pb[i] - b'a') as usize] += 1;
        }
        if scount == pcount { ans.push(0); }

        // 枚举所有大小为 k 的子窗口
        for i in 0..(slen - plen) {
            scount[(sb[i] - b'a') as usize] -= 1;
            scount[(sb[i + plen] - b'a') as usize] += 1;
            if scount == pcount { ans.push(i as i32 + 1); }
        }

        ans
    }
}