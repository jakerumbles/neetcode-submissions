impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        // [1,2,3,4,5]
        // [3,4,5]
        // [5]

        // Recursive
        let mid_idx = nums.len() / 2;
        let middle: i32 = nums[mid_idx];

        // println!("nums: {nums:?}");
        // println!("target: {target}");
        // println!("middle: {middle}, mid_idx: {mid_idx}\n");

        if target == middle {
            // target found
            return mid_idx as i32;
        } 

        if nums.len() == 1 { return -1; }

        if target > middle {
            if mid_idx == nums.len() -1 { return -1; }
            let idx = Self::search(nums[(mid_idx as usize + 1)..nums.len()].to_vec(), target);
            if idx != -1 {
                let offset = mid_idx + 1;
                return idx + offset as i32;
            } else { return idx; }
        // target < middle
        } else {
            let idx = Self::search(nums[0..mid_idx as usize].to_vec(), target);
            if idx != -1 {
                // let offset = nums.len() - mid_idx;
                // return idx + offset as i32;
                return idx;
            } else { return idx; }
        }
    }
}
