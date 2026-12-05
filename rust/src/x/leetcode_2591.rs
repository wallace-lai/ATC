struct Solution;

impl Solution {
    pub fn dist_money(money: i32, children: i32) -> i32 {
        // 每个儿童至少 1 美元
        if money < children {
            return -1;
        }

        // 先尽量让更多儿童拿到 8 美元
        let mut ans = (money / 8).min(children);
        let mut left_money = money - ans * 8;
        let mut left_children = children - ans;

        if left_children == 0 {
            // 所有儿童都已经拿到 8 美元，但还有剩余钱
            // 剩余钱必须加给某个儿童，使其不再是 8 美元
            if left_money > 0 {
                ans -= 1;
            }
        } else if left_children == 1 {
            // 只剩一个儿童没分到钱
            // left_money == 0：没钱给他，需要拆一个 8
            // left_money == 4：不能给他恰好 4，需要拆一个 8
            if left_money == 0 || left_money == 4 {
                ans -= 1;
            }
        } else {
            // 还剩至少两个儿童没分到钱
            // 如果剩余钱不够给这些儿童每人至少 1，需要拆掉若干个 8
            if left_money < left_children {
                let need = left_children - left_money;
                // 每拆一个 8，剩余钱 +8，剩余儿童 +1，净增加 7 美元可用
                let decrease = (need + 6) / 7; // 向上取整
                ans -= decrease;
            }
        }

        ans
    }
}