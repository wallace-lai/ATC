struct Solution;

use std::collections::HashSet;

#[cfg(any())]
impl Solution {
    // 法一：固定大小滑动窗口
    fn update_count(det: i32, c: u8, count: &mut [i32; 4]) {
        match c {
            b'U' => count[0] += det,
            b'D' => count[1] += det,
            b'L' => count[2] += det,
            b'R' => count[3] += det,
            _ => unreachable!(),
        }
    }

    fn calc_position(count: &[i32; 4], window: &[i32; 4]) -> (i32, i32) {
        let u = count[0] - window[0];
        let d = count[1] - window[1];
        let l = count[2] - window[2];
        let r = count[3] - window[3];
        (0 - l + r, 0 - d + u)
    }

    pub fn distinct_points(s: String, k: i32) -> i32 {
        let k = k as usize;
        let b = s.as_bytes();

        // 统计整体情况
        let mut count = [0; 4];
        for &c in b.iter() {
            Self::update_count(1, c, &mut count);
        }

        let mut set: HashSet<(i32, i32)> = HashSet::new();
        let mut win = [0; 4];
        for (right, &c) in b.iter().enumerate() {
            // 扩展窗口
            Self::update_count(1, c, &mut win);
            if right + 1 < k { continue; }

            // 窗口大小刚好为 K
            let p = Self::calc_position(&count, &win);
            set.insert(p);

            // 收缩窗口
            Self::update_count(-1, b[right + 1 - k], &mut win);
        }

        set.len() as _
    }
}

// 法二：法一的性能优化
impl Solution {
    #[inline]
    fn delta(c: u8) -> (i32, i32) {
        match c {
            b'U' => (0, 1),
            b'D' => (0, -1),
            b'L' => (-1, 0),
            b'R' => (1, 0),
            _ => unreachable!(),
        }
    }

    pub fn distinct_points(s: String, k: i32) -> i32 {
        let b = s.as_bytes();
        let n = b.len();
        let k = k as usize;

        // 题目保证 1 <= k <= n
        if k == n { return 1; }

        // 维护总位移
        let mut total_x = 0;
        let mut total_y = 0;
        for &c in b {
            let (dx, dy) = Self::delta(c);
            total_x += dx;
            total_y += dy;
        }

        // 初始窗口为前 K 个字符
        let mut win_x = 0;
        let mut win_y = 0;
        for &c in &b[..k] {
            let (dx, dy) = Self::delta(c);
            win_x += dx;
            win_y += dy;
        }

        let mut set = HashSet::with_capacity(n - k + 1);
        // 删除前 K 个字符后的终点
        set.insert((total_x - win_x, total_y - win_y));

        // 枚举所有长度为 K 的窗口
        for i in k..n {
            // 进一个字符，再出一个字符
            let (dx_in, dy_in) = Self::delta(b[i]);
            win_x += dx_in;
            win_y += dy_in;

            let (dx_out, dy_out) = Self::delta(b[i - k]);
            win_x -= dx_out;
            win_y -= dy_out;

            set.insert((total_x - win_x, total_y - win_y));
        }

        set.len() as _
    }
}
