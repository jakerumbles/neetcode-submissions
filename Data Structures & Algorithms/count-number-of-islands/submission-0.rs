impl Solution {
    pub fn num_islands(grid: Vec<Vec<char>>) -> i32 {
        let mut count = 0;

        let grid_rows = grid.len();
        let grid_cols = grid[0].len();

        let mut visited = vec![vec![false; grid[0].len()]; grid.len()];
        let mut stack: VecDeque<(usize, usize)> = VecDeque::new();

        for (row_idx, row) in grid.iter().enumerate() {
            for (col_idx, loc) in row.iter().enumerate() {
                // println!("Checking ({row_idx},{col_idx})");                
                // Only care about 1's that havent' been visited yet
                if *loc == '1' && !visited[row_idx][col_idx] {
                    visited[row_idx][col_idx] = true;
                    stack.push_front((row_idx, col_idx));
                    // println!("start {row_idx},{col_idx} stack: {:?}", stack);

                    // Now we do DFS if we find a "1" that hasn't been visited
                    while let Some(node) = stack.pop_front() {
                        // Get neighbor points: DOWN, UP, LEFT, RIGHT
                        const DIRS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
                        for (dr, dc) in DIRS {
                            let (Some(nr), Some(nc)) = (node.0.checked_add_signed(dr), node.1.checked_add_signed(dc)) else { continue };
                            if nr >= grid_rows || nc >= grid_cols { continue };

                            // Valid point
                            if grid[nr][nc] == '1' && !visited[nr][nc] {
                                visited[nr][nc] = true;
                                stack.push_front((nr, nc));
                            }
                        }
                    }
                    // Whole island has now been mapped
                    count += 1;
                    // println!("end {row_idx},{col_idx} stack: {:#?}", stack);

                } else {
                    // 0's get marked visited
                    visited[row_idx][col_idx] = true;
                }
            }
        }



        count
    }
}