// Definition for a binary tree node.
// #[derive(Debug, PartialEq, Eq)]
// pub struct TreeNode {
//     pub val: i32,
//     pub left: Option<Rc<RefCell<TreeNode>>>,
//     pub right: Option<Rc<RefCell<TreeNode>>>,
// }
//
// impl TreeNode {
//     #[inline]
//     pub fn new(val: i32) -> Self {
//         TreeNode {
//             val,
//             left: None,
//             right: None,
//         }
//     }
// }

use std::rc::Rc;
use std::cell::RefCell;

impl Solution {
    pub fn max_depth(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        let mut left_max = 0;
        let mut right_max = 0;

        let Some(root) = root else { return 0; };

        // Recursive calls down left and right sides
        if let Some(l_node) = root.borrow().left.clone() {
            left_max = Self::max_depth(Some(l_node));
        }

        if let Some(r_node) = root.borrow().right.clone() {
            right_max = Self::max_depth(Some(r_node));
        }

        // match root.borrow().left.clone() {
        //     Some(l_node) => {
        //         left_max = Self::max_depth(Some(l_node));
        //     }
        //     None => { return 0; }
        // }

        // match root.borrow().right.clone() {
        //     Some(r_node) => {
        //         right_max = Self::max_depth(Some(r_node));
        //     }
        //     None => { _; }
        // }


        return left_max.max(right_max) + 1; // 1 is this root node, + count of max depth below
    }
}
