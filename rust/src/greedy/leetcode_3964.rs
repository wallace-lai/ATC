struct Solution;

impl Solution {
    // 法一：差分数组
    // 思路：统计每个位置被多少个灯泡照亮，记作count。
    // 那么count[i] = 0 的那些位置就需要额外的灯泡照亮了
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();

        let mut diff = vec![0; n + 1];
        for i in 0..n {
            let v = lights[i];
            if v > 0 {
                let l = 0.max(i as i32 - v);
                let r = std::cmp::min(i as i32 + v + 1, n as i32);
                diff[l as usize] += 1;
                diff[r as usize] -= 1;
            }
        }

        let mut ans = 0;
        let mut sumd = 0;
        for i in 0..n {
            sumd += diff[i];
            if sumd == 0 {
                // 在 i + 1 处安装一个灯泡，照亮范围 [i, i + 2]
                ans += 1;
                sumd += 1;  // diff[i] += 1 直接更新到 sumd 中
                let r = (i + 3).min(n);
                diff[r] -= 1;
            }
        }

        ans
    }
}