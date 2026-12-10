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
    pub fn merge_two_lists(mut list1: Option<Box<ListNode>>, mut list2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy = ListNode::new(0);
        let mut tail = &mut dummy;

        while let (Some(a), Some(b)) = (&list1, &list2) {
            // println!("node1: {}, node2: {}", a.val, b.val);
            let src = if a.val <= b.val { &mut list1 } else { &mut list2 };
            // println!("src: {src:?}");
            let mut node = src.take().unwrap();
            // println!("src: {src:?}, node: {node:?}");
            // Increment source list
            *src = node.next.take();
            // println!("src: {src:?}, node: {node:?}\n");
            // Add new node to new list
            tail.next = Some(node);
            tail = tail.next.as_mut().unwrap();
        }

        tail.next = list1.or(list2);
        dummy.next
        
    }
}
