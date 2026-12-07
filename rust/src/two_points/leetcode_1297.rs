struct Solution;

use std::collections::HashMap;
use std::collections::hash_map::Entry;

impl Solution {
    #[cfg(any())]
    // 法一：固定大小滑动窗口
    // 可改进空间：
    // 1. 窗口计数用 HashMap 是浪费 —— 换定长数组
    // 2. 用 &[u8] 做 key 是 O(k) 的哈希和 O(nk) 的内存 —— 换滚动哈希
    pub fn max_freq(s: String, max_letters: i32, min_size: i32, _max_size: i32) -> i32 {
        let k = min_size as usize;
        let b = s.as_bytes();
        let n = b.len();
        let limit = max_letters as usize;

        let mut ans = 0;
        // 子串 --> 子串出现的次数
        let mut map = HashMap::with_capacity(n - k + 1);
        // （窗口内）字符 --> 字符出现的次数
        let mut win = HashMap::new();
        
        // 前 K 个字符
        for &c in &b[..k] {
            *win.entry(c).or_insert(0) += 1;
        }
        if win.len() <= limit {
            let entry = map.entry(&b[..k]).or_insert(0);
            *entry += 1;
            ans = ans.max(*entry);
        }

        // 遍历所有大小为 K 的窗口
        for i in k..n {
            // 先进一个字符
            *win.entry(b[i]).or_insert(0) += 1;

            // 再出一个字符
            match win.entry(b[i - k]) {
                Entry::Occupied(mut e) => {
                    let v = e.get_mut();
                    *v -= 1;
                    if *v == 0 { e.remove(); }
                },
                Entry::Vacant(_) => {}
            }

            // 如果窗口内不同字符数符合要求，则将子串插入哈希表
            if win.len() <= limit {
                let entry = map.entry(&b[i + 1 - k..=i]).or_insert(0);
                *entry += 1;
                ans = ans.max(*entry);
            }
        }

        ans
    }

    // 法二：法一的性能改进版
    pub fn max_freq(s: String, max_letters: i32, min_size: i32, _max_size: i32) -> i32 {
        let b = s.as_bytes();
        let n = b.len();
        let k = min_size as usize;
        let limit = max_letters as usize;

        if n < k { return 0; }
        const BASE: u64 = 26;

        // base^(k - 1) 用于去掉窗口最左边的字符
        let mut base_pow: u64 = 1;
        for _ in 1..k {
            base_pow = base_pow.wrapping_mul(BASE);
        }
        
        // 窗口字符计数（小写字母）与不同字符数
        let mut count = [0u32; 26];
        let mut distinct = 0usize;

        // 初始化前 k 个字符的哈希与计数
        let mut hash: u64 = 0;
        for &c in &b[..k] {
            let d = (c - b'a') as u64;
            hash = hash.wrapping_mul(BASE).wrapping_add(d);
            let idx = d as usize;
            if count[idx] == 0 { distinct += 1; }
            count[idx] += 1;
        }

        let mut map: HashMap<u64, i32> = HashMap::new();
        let mut ans = 0;

        if distinct <= limit {
            let e = map.entry(hash).or_insert(0);
            *e += 1;
            ans = ans.max(*e);
        }

        for i in k..n {
            // 滚动哈希：去掉 b[i - k] 再加入 b[i]
            let d_out = (b[i - k] - b'a') as u64;
            let d_in = (b[i] - b'a') as u64;
            hash = hash
                .wrapping_sub(d_out.wrapping_mul(base_pow))
                .wrapping_mul(BASE)
                .wrapping_add(d_in);

            // 更新窗口计数（先入后出）
            let idx_in = d_in as usize;
            if count[idx_in] == 0 { distinct += 1; }
            count[idx_in] += 1;

            let idx_out = d_out as usize;
            count[idx_out] -= 1;
            if count[idx_out] == 0 { distinct -= 1; }

            if distinct <= limit {
                let e = map.entry(hash).or_insert(0);
                *e += 1;
                ans = ans.max(*e);
            }
        }

        ans
    }
}