struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：枚举
    // 时间复杂度：O(n^2)
    pub fn count_rotations(s: String, k: i32) -> i32 {
        let b = s.as_bytes();
        let n = b.len();

        let mut ans = 0;
        for l in 0..n {
            let mut tmp = 0;
            for i in 1..n {
                if b[(l + i) % n] == b[(l + i + 1) % n] {
                    tmp += 1;
                }
            }
            if tmp == k { ans += 1; }
        }

        ans
    }

    // 法二：固定大小滑动窗口
    // 时间复杂度：O(n)
    pub fn count_rotations(s: String, k: i32) -> i32 {
        let b = s.as_bytes();
        let n = b.len();

        let mut v = b.to_vec();
        v.extend(b.iter());

        let mut d = vec![0; v.len()];
        for i in 0..(n - 1) {
            d[i] = if v[i] == v[i + 1] { 1 } else { 0 };
        }

        let mut ans = 0;

        // 前 n 个元素
        let mut score = d.iter().filter(|&&x| x == 1).count() as i32;
        if score == k { ans += 1; }

        // 枚举所有大小为 n 的子窗口
        let mut r = n - 1;
        for l in 1..n {
            // 先进一个元素，再出一个元素
            d[r] = if v[r] == v[r + 1] { 1 } else { 0 };
            score += d[r];
            r += 1;

            score -= d[l - 1];

            if score == k { ans += 1; }
        }

        ans
    }
}
