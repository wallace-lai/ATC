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
    // 法一：自顶向下递归
    pub fn merge_k_lists(mut lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        fn merge_two_lists(
            mut l1: Option<Box<ListNode>>,
            mut l2: Option<Box<ListNode>>,
        ) -> Option<Box<ListNode>> {
            let mut dummy = ListNode::new(0);
            let mut tail = &mut dummy;

            loop {
                // 优化：把两个头的 val 先取成 Copy 值
                // 避免 match 借用 l1/l2 导致 arm 内无法 take
                let v1 = l1.as_ref().map(|n| n.val);
                let v2 = l2.as_ref().map(|n| n.val);

                match (v1, v2) {
                    (Some(a), Some(b)) => {
                        // 优化：用 if-else 表达式产出 node，消除重复的 tail 赋值
                        let node = if a <= b {
                            let mut n = l1.take().unwrap();
                            l1 = n.next.take();
                            n
                        } else {
                            let mut n = l2.take().unwrap();
                            l2 = n.next.take();
                            n
                        };
                        
                        tail.next = Some(node);
                        tail = tail.next.as_mut().unwrap();
                    },
                    _ => {
                        // 优化：至少有一个为空，用 or 一行替代 if-else
                        tail.next = l1.or(l2);
                        break;
                    }
                }
            }

            dummy.next
        }

        fn do_merge(
            lists: &mut [Option<Box<ListNode>>],
            left: usize,
            right: usize,
        ) -> Option<Box<ListNode>> {
            if left == right { return lists[left].take(); }

            // 优化：两元素直接合并，省一次递归 + 一次 take
            if left + 1 == right {
                return merge_two_lists(lists[left].take(), lists[right].take());
            }

            let mid = left + (right - left) / 2;
            let l1 = do_merge(lists, left, mid);
            let l2 = do_merge(lists, mid + 1, right);
            merge_two_lists(l1, l2)

        }

        // 优化：过滤空链表，避免无效合并
        lists.retain(|l| l.is_some());
        if lists.is_empty() { return None; }

        let n = lists.len();
        do_merge(&mut lists, 0, n - 1)
    }

    // 法二：自底向上归并
    pub fn merge_k_lists(mut lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        fn merge_two_lists(
            mut l1: Option<Box<ListNode>>,
            mut l2: Option<Box<ListNode>>,
        ) -> Option<Box<ListNode>> {
            let mut dummy = ListNode::new(0);
            let mut tail = &mut dummy;

            loop {
                // 优化：把两个头的 val 先取成 Copy 值
                // 避免 match 借用 l1/l2 导致 arm 内无法 take
                let v1 = l1.as_ref().map(|n| n.val);
                let v2 = l2.as_ref().map(|n| n.val);

                match (v1, v2) {
                    (Some(a), Some(b)) => {
                        // 优化：用 if-else 表达式产出 node，消除重复的 tail 赋值
                        let node = if a <= b {
                            let mut n = l1.take().unwrap();
                            l1 = n.next.take();
                            n
                        } else {
                            let mut n = l2.take().unwrap();
                            l2 = n.next.take();
                            n
                        };
                        
                        tail.next = Some(node);
                        tail = tail.next.as_mut().unwrap();
                    },
                    _ => {
                        // 优化：至少有一个为空，用 or 一行替代 if-else
                        tail.next = l1.or(l2);
                        break;
                    }
                }
            }

            dummy.next
        }
        
        // 优化：过滤空链表，避免无效合并
        lists.retain(|l| l.is_some());
        if lists.is_empty() { return None; }

        // 自底向上迭代归并，避免递归
        while lists.len() > 1 {
            let mut next = Vec::with_capacity((lists.len() + 1) / 2);
            let mut iter = lists.into_iter();
            while let Some(l1) = iter.next() {
                let l2 = iter.next().unwrap_or(None);
                next.push(merge_two_lists(l1, l2));
            }
            lists = next;
        }

        lists.pop().unwrap()
    }
}