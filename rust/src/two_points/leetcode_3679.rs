struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn min_arrivals_to_discard(mut arrivals: Vec<i32>, w: i32, m: i32) -> i32 {
        let k = w as usize;
        let mut ans = 0;
        let mut count: HashMap<i32, i32> = HashMap::new();

        for right in 0..arrivals.len() {
            let key = &mut arrivals[right];
            let val = count.entry(*key).or_insert(0);
            if *val == m {
                // key 个数已达上限，需丢弃。在 key 将来要离开窗口时
                // 不能修改 count，因此这里将其置为 0
                *key = 0;
                ans += 1;
            } else {
                *val += 1;
            }

            if right + 1 < k { continue; }
            *count.entry(arrivals[right + 1 - k]).or_insert(0) -= 1;
        }

        ans
    }
}
