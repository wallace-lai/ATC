struct Solution;

use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let n = nums.len();

        // num --> pos
        let mut pos: HashMap<i32, usize> = HashMap::with_capacity(n);
        for (i, &num) in nums.iter().enumerate() {
            pos.insert(num, i);
        }

        for op in operations.iter() {
            if let Some(&i) = pos.get(&op[0]) {
                nums[i] = op[1];
                pos.remove(&op[0]);
                pos.insert(op[1], i);
            }
        }
        
        nums
    }
}