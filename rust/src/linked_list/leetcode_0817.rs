
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { val, next: None }
    }
}

struct Solution;

use std::collections::HashSet;

impl Solution {
    pub fn num_components(head: Option<Box<ListNode>>, nums: Vec<i32>) -> i32 {
        let mut ans = 0;
        let set: HashSet<i32> = nums.iter().map(|i| *i).collect();

        let mut prev = false;
        let mut list = &head;
        while let Some(node) = list.as_ref() {
            if set.contains(&node.val) {
                if prev == false { prev = true; }
            } else {
                if prev == true {
                    ans += 1;
                    prev = false;
                }
            }

            list = &node.next;
        }
        if prev == true { ans += 1; }

        ans
    }
}