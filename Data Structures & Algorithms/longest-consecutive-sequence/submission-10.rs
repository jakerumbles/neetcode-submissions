use std::collections::HashSet;

impl Solution {
    pub fn longest_consecutive(nums: Vec<i32>) -> i32 {
        if nums.len() == 0 { return 0; } else if nums.len() == 1 { return 1; }

        let mut set = HashSet::new();

        // Build set and find min/max for optimization
        for num in &nums {
            set.insert(num);
        }
        println!("OG set: {:?}", set);
        // if set.len() == 0 { return 0; } else if set.len() == 1 { return 1; }

        let mut tests = HashSet::new();

        let mut min = 10_i32.pow(9);
        let mut max = -10_i32.pow(9);

        // Find test numbers
        for num in &nums {
            // if *num < min { min = *num; }
            // if *num > max { max = *num; }

            let plus_one = num + 1;
            let minus_one = num - 1;
            if let (None, Some(_)) = (set.get(&minus_one), set.get(&plus_one)) {
                tests.insert(num);
            }
        }
        println!("tests: {:?}", tests);
        if tests.len() == 0 { return 1; }
        // println!("min: {min}, max: {max}");

        let mut highest_consecutive: i32 = 0;
        let mut count = 1;

        for num in tests {
            let mut pointer = *num;
            while let Some(_) = set.get(&(pointer + 1)) {
                count += 1;
                pointer += 1;
            }
            if count > highest_consecutive { highest_consecutive = count; }
            count = 1;
        }

        highest_consecutive
    }
}
