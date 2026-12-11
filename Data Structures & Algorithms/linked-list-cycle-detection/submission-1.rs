// Definition for singly-linked list.
// #[derive(PartialEq, Eq, Clone, Debug)]
// pub struct ListNode {
//     pub val: i32,
//     pub next: *mut ListNode,
// }
//
// impl ListNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         ListNode { next: std::ptr::null_mut(), val }
//     }
// }

use std::collections::HashSet;

impl Solution {
    pub fn has_cycle(head: *mut ListNode) -> bool {
        if head.is_null() { return false; }
        let mut set: HashSet<*mut ListNode> = HashSet::new();

        let mut curr = head;
        loop {
            unsafe {
                if (*curr).next.is_null() {
                    return false;
                }
                // Cycle found
                else if set.contains(&(*curr).next) {
                    return true;
                } else {
                    set.insert(curr);
                    curr = (*curr).next;
                }
            }   
        }
    }
}
