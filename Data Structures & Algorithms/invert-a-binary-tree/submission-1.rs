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
    pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
        // Swap first
        let Some(mut r) = root else { return None; };

        let mut left = r.borrow_mut().left.take();
        let mut right = r.borrow_mut().right.take();

        if let Some(root) = left {
            left = Self::invert_tree(Some(root));
        }

        if let Some(root) = right {
            right = Self::invert_tree(Some(root));
        }

        r.borrow_mut().left = right;
        r.borrow_mut().right = left;

        Some(r)
    }
}
