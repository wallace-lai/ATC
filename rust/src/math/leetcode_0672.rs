struct Solution;

// 法一：数学
use std::collections::HashSet;

impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        // 只需关注前 min(6, n) 个灯泡
        let m = n.min(6);
        let mask = (1 << m) - 1;
        let flips = [
            0b111111 & mask,
            0b101010 & mask,
            0b010101 & mask,
            0b001001 & mask,
        ];

        let mut st = HashSet::new(); // 去重

        // 枚举哪些开关按了奇数次
        for i in 0..16 {
            let k = (i as u32).count_ones() as i32; // 有 k 个开关按了奇数次
            if k <= presses && (presses - k) % 2 == 0 {
                let mut state = 0;
                for j in 0..4 {
                    if (i >> j) & 1 != 0 {
                        // 开关 j 按了奇数次
                        state ^= flips[j]; // 反转编号在 flip 中的灯泡
                    }
                }
                st.insert(state);
            }
        }

        st.len() as i32
    }
}