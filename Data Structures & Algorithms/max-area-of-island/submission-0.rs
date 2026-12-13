impl Solution {
    pub fn max_area_of_island(grid: Vec<Vec<i32>>) -> i32 {
        let grid_rows = grid.len();
        let grid_cols = grid[0].len();

        let mut visited = vec![vec![false; grid_cols]; grid_rows];
        let mut queue = std::collections::VecDeque::new();

        let mut max_area_found = 0;

        for (row_idx, row) in grid.iter().enumerate() {
            for (col_idx, loc) in row.iter().enumerate() {
                if *loc == 1 && !visited[row_idx][col_idx] {
                    // println!("{} found!", *loc);
                    // New island discovered to explore with DFS
                    visited[row_idx][col_idx] = true;
                    queue.push_front((row_idx, col_idx));

                    let mut island_size = 0;

                    while let Some(land) = queue.pop_front() {
                        // println!("land: {land:?}");
                        island_size += 1;
                        let surrounding_points = Self::get_surrounding_nodes(land, grid_rows, grid_cols);
                        
                        // Filter surrounding points to only unvisited 1's
                        let more_land: Vec<(usize, usize)> = surrounding_points
                            .into_iter()
                            .filter(|p| { grid[p.0][p.1] == 1 && !&visited[p.0][p.1] })
                            .collect();
                        // println!("more land: {:?}", more_land);

                        for (land_row, land_col) in more_land {
                            visited[land_row][land_col] = true;
                            queue.push_front((land_row, land_col));
                        }
                    }

                    max_area_found = max_area_found.max(island_size);

                } else if *loc == 0 {
                    visited[row_idx][col_idx] = true;
                }
            }
        }

        max_area_found
    }

    fn get_surrounding_nodes(point: (usize, usize), rows: usize, cols: usize) -> Vec<(usize, usize)> {
        const DIRS: [(isize, isize); 4] = [(1, 0), (-1, 0), (0, -1), (0, 1)];

        let mut found_points = vec![];

        for (dr, dc) in DIRS {
            // Lower bound: Only yield points zero or above
            if let (Some(nr), Some(nc)) = (point.0.checked_add_signed(dr), point.1.checked_add_signed(dc)) {
                // Upper bound: Only consider coordinates inside the graph
                if nr >= rows || nc >= cols { continue };

                // Valid point found
                found_points.push((nr, nc));
            }
            else { continue };
        }

        found_points
    }
}
