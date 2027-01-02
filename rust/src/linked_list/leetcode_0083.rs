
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

impl Solution {
    // 法一：迭代删除
    pub fn delete_duplicates(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode { val: 0, next: head });
        let mut curr = &mut dummy;
        let mut prev = None;

        while curr.next.is_some() {
            let curr_val = curr.next.as_ref().unwrap().val;
            if prev.is_none() {
                prev = Some(curr_val);
                curr = curr.next.as_mut().unwrap();
                continue;
            }

            if curr_val != prev.unwrap() {
                // 首次出现不同元素，更新 prev 值和 curr 指针
                prev = Some(curr_val);
                curr = curr.next.as_mut().unwrap();
            } else {
                // 出现相同元素
                let tmp = curr.next.take().unwrap();
                curr.next = tmp.next;
            }
        }

        dummy.next
    }
}