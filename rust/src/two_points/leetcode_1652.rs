struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：O(nk)
    pub fn decrypt(code: Vec<i32>, k: i32) -> Vec<i32> {
        if k == 0 { return vec![0; code.len()]; }
        let mut v = vec![0; code.len()];

        let n = v.len() as i32;
        for i in 0..v.len() {
            let mut sum = 0;
            if k > 0 {
                for x in 1..=k {
                    let idx = (i as i32 + x) % n;
                    sum += code[idx as usize];
                }
            } else {
                for x in k..=-1 {
                    let idx = (i as i32 + x + n) % n;
                    sum += code[idx as usize];
                }
            }
            v[i] = sum;
        }

        v
    }

    #[cfg(any())]
    // 法二：O(n) 滑动窗口
    pub fn decrypt(code: Vec<i32>, k: i32) -> Vec<i32> {
        let n = code.len();
        if k == 0 { return vec![0; n]; }

        let mut v: Vec<i32> = Vec::with_capacity(n + n);
        v.extend(code.iter());
        v.extend(code.iter());

        let mut ans = Vec::with_capacity(n);
        let mut sum = 0;
        if k > 0 {
            // k > 0，第一个窗口为 [1, 1 + k)
            let k = k as usize;
            for i in 1..(n + k) {
                // 扩展窗口
                sum += v[i];
                if i < k { continue; }

                // 窗口大小刚好为 K
                ans.push(sum);

                // 收缩窗口
                sum -= v[i + 1 - k];
            }
        } else {
            // k < 0，第一个窗口为 [n - k, n)
            // ...
        }

        ans
    }

    // 法三：法二性能优化版
    // 时间复杂度：O(n)
    pub fn decrypt(code: Vec<i32>, k: i32) -> Vec<i32> {
        let n = code.len();
        if k == 0 { return vec![0; n]; }

        // 计算第一个窗口的右开端点
        let mut r = if k > 0 { k as usize + 1 } else { n };
        let k = k.abs() as usize;

        // 计算第一个窗口的元素和
        let mut s = code[r - k..r].iter().sum::<i32>();

        let mut ans = vec![0; n];
        for i in 0..n {
            ans[i] = s;
            s += code[r % n] - code[(r - k) % n];
            r += 1;
        }

        ans
    }
}
