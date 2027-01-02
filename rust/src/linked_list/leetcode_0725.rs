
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
    // 法一
    // 链表节点数为 n，a = n / k， b = n % k
    pub fn split_list_to_parts(head: Option<Box<ListNode>>, k: i32) -> Vec<Option<Box<ListNode>>> {
        let k = k as usize;

        let mut n = 0;
        let mut l = &head;
        while let Some(node) = l.as_ref() {
            n += 1;
            l = &node.next;
        }

        let a = n / k;
        let b = n % k;
        l = &head;

        let mut ans = Vec::with_capacity(k);
        for i in 0..k {
            let mut dummy = Box::new(ListNode::new(0));
            let mut tail = &mut dummy;

            let mut count = if i < b { a as i32 + 1 } else { a as i32 };
            while count > 0 {
                if let Some(node) = l.as_ref() {
                    tail.next = Some(Box::new(ListNode::new(node.val)));
                    tail = tail.next.as_mut().unwrap();
                    l = &node.next;

                    count -= 1;
                }
            }

            ans.push(dummy.next);
        }

        ans
    }
}