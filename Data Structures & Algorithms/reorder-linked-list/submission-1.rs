// Definition for singly-linked list.
// #[derive(PartialEq, Eq, Clone, Debug)]
// pub struct ListNode {
//     pub val: i32,
//     pub next: Option<Box<ListNode>>,
// }
//
// impl ListNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         ListNode { next: None, val }
//     }
// }

impl Solution {
    pub fn reorder_list(head: &mut Option<Box<ListNode>>) {
        // Find length first, so can find middle index for splitting
        let mut curr = head.as_ref();
        let mut len = 0;

        while let Some(node) = curr {
            len += 1;
            curr = node.next.as_ref();
        }
        
        // Find middle and split list
        let mid_idx = (len + 1) / 2;
        // println!("Len: {len}, mid_idx: {mid_idx}");

        let mut cursor = &mut *head;
        for _ in 0..mid_idx {
            cursor = &mut cursor.as_mut().unwrap().next;
        }
        let mid_node: Option<Box<ListNode>> = cursor.take();
        // println!("mid_node: {:?}", mid_node);

        // Reverse 2nd list
        let mut prev = None;
        let mut curr = mid_node;

        while let Some(mut node) = curr {
            let next = node.next.take();
            node.next = prev;
            prev = Some(node);
            curr = next;
        }
        // println!("last node: {prev:?}");
        let mut right = prev;
        // println!("head: {head:?}");

        // Finally reorder list
        let mut curr = head.as_mut();
        while let Some(l) = curr {
            let Some(mut r) = right.take() else { break };
            right = r.next.take();
            r.next = l.next.take();
            l.next = Some(r);
            curr = l.next.as_mut().unwrap().next.as_mut();
        }

    }
}
