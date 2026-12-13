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
use std::collections::VecDeque;

impl Solution {
    pub fn level_order(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<Vec<i32>> {
        let mut levels: Vec<Vec<i32>> = vec![];
        let mut queue = VecDeque::new();

        if root.is_none() { return vec![]; }

        let root = root.unwrap().clone();

        queue.push_back(root);

        while !queue.is_empty() {
            // println!("queue: {:#?}", queue);
            let mut level = Vec::with_capacity(queue.len());
            for _ in 0..queue.len() {
                let node = queue.pop_front().unwrap();
                level.push(node.borrow().val);
                if let Some(l_node) = node.borrow().left.clone() {
                    queue.push_back(l_node);
                }
    
                if let Some(r_node) = node.borrow().right.clone() {
                    queue.push_back(r_node);
                } 
            
            }
            // println!("level: {:?}", level);

            levels.push(level);
        }

        levels
    }
}