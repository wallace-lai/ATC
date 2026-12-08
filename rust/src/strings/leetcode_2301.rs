struct Solution;

use std::collections::{
    HashMap,
    HashSet
};

impl Solution {
    #[cfg(any())]
    // 法一：暴力枚举 + 哈希表
    pub fn match_replacement(p: String, q: String, mappings: Vec<Vec<char>>) -> bool {
        let pb = p.as_bytes();
        let qb = q.as_bytes();
        let n = pb.len();
        let m = qb.len();

        let mut map: HashMap<u8, HashSet<u8>> = HashMap::new();
        for item in mappings.iter() {
            map.entry(item[0] as u8).or_default().insert(item[1] as u8);
        }

        for i in 0..(n - m + 1) {
            let mut ok = true;

            for j in 0..m {
                let pc = pb[i + j];
                let qc = qb[j];
                if pc == qc { continue; }

                if !map.get(&qc).map_or(false, |s| s.contains(&pc)) {
                    ok = false;
                    break;
                }
            }

            if ok { return true; }
        }

        false
    }

    // 法二：法一的性能优化版本
    // 思路：位运算代替双层哈希表，大幅提升性能
    pub fn match_replacement(p: String, q: String, mappings: Vec<Vec<char>>) -> bool {
        // 字符转对应下标
        fn c2i(c: u8) -> usize {
            if b'0' <= c && c <= b'9' {
                return (c - b'0') as usize;
            }
            if b'A' <= c && c <= b'Z' {
                return (c - b'A' + 10) as usize;
            }
            // 题目保证字符串只含大小写字母和数字
            return (c - b'a' + 36) as usize;
        }

        let pb = p.as_bytes();
        let qb = q.as_bytes();
        let n = pb.len();
        let m = qb.len();

        let mut allowed = vec![0u64; 64];
        for i in 0..62 {
            allowed[i] = 1u64 << i;
        }
        for i in mappings.iter() {
            allowed[c2i(i[0] as u8)] |= 1u64 << c2i(i[1] as u8);
        }

        for i in 0..(n - m + 1) {
            let mut ok = true;

            for j in 0..m {
                let pc = pb[i + j];
                let qc = qb[j];
                if pc == qc { continue; }

                if (allowed[c2i(qc)] & (1u64 << c2i(pc))) == 0 {
                    ok = false;
                    break;
                }
            }

            if ok { return true; }
        }

        false
    }
}