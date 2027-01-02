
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
    #[cfg(any())]
    // 法一：递归
    // 思路：先递归处理 next，再决定当前节点是保留还是删除
    pub fn remove_elements(head: Option<Box<ListNode>>, val: i32) -> Option<Box<ListNode>> {
        fn remove(
            head: Option<Box<ListNode>>,
            val: i32
        ) -> Option<Box<ListNode>> {
            match head {
                None => None,
                Some(mut node) => {
                    if node.val == val {
                        // 当前节点需要删除，直接返回处理后的 next
                        remove(node.next, val)
                    } else {
                        // 保留当前节点，递归处理 next
                        node.next = remove(node.next, val);
                        Some(node)
                    }
                }
            }
        }

        remove(head, val)
    }

    #[cfg(any())]
    // 法二：迭代（take）
    pub fn remove_elements(head: Option<Box<ListNode>>, val: i32) -> Option<Box<ListNode>> {
        fn remove(
            head: Option<Box<ListNode>>,
            val: i32
        ) -> Option<Box<ListNode>> {
            let mut dummy = Box::new(ListNode { val: 0, next: head });
            let mut curr = &mut dummy;

            while curr.next.is_some() {
                if curr.next.as_ref().unwrap().val == val {
                    // 先 take 出 next，再接上它的 next
                    let tmp = curr.next.take().unwrap();
                    curr.next = tmp.next;
                } else {
                    curr = curr.next.as_mut().unwrap();
                }
            }

            dummy.next
        }

        remove(head, val)
    }

    // 法三：迭代（match + loop）
    pub fn remove_elements(head: Option<Box<ListNode>>, val: i32) -> Option<Box<ListNode>> {
        fn remove(
            head: Option<Box<ListNode>>,
            val: i32
        ) -> Option<Box<ListNode>> {
            let mut dummy = Some(Box::new(ListNode { val: 0, next: head }));
            let mut curr = &mut dummy;

            loop {
                match curr {
                    // 理论上不会走到 None
                    None => return dummy.unwrap().next,
                    Some(node) if node.next.as_ref().map_or(false, |n| n.val == val) => {
                        node.next = node.next.take().unwrap().next;
                    },
                    Some(node) => {
                        curr = &mut node.next;
                    }
                }
            }
        }

        remove(head, val)
    }
}