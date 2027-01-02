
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
    // 法一：哈希表 + 迭代删除
    pub fn delete_duplicates(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        // 统计 val 出现的次数
        let mut count = [0u8; 256];
        let mut list = &head;
        while let Some(node) = list.as_ref() {
            let idx = (node.val + 100) as usize;
            count[idx] = count[idx].saturating_add(1);
            list = &node.next;
        }

        // 只保留出现次数为 1 的节点
        let mut dummy = Box::new(ListNode { val: 0, next: head });
        let mut curr = &mut dummy;

        while curr.next.is_some() {
            let curr_val = curr.next.as_ref().unwrap().val;
            if count[(curr_val + 100) as usize] != 1 {
                let tmp = curr.next.take().unwrap();
                curr.next = tmp.next;
            } else {
                curr = curr.next.as_mut().unwrap();
            }
        }

        dummy.next
    }
}