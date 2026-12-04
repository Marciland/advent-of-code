struct Vec2D {
    x: usize,
    y: usize,
}

fn get_trees(grid: &[Vec<char>]) -> Vec<Vec2D> {
    let mut tree_positions = Vec::new();

    for (y, line) in grid.iter().enumerate() {
        for (x, char) in line.iter().enumerate() {
            if *char == '#' {
                tree_positions.push(Vec2D { x, y });
            }
        }
    }

    tree_positions
}

fn count_squares(grid: &[Vec<char>]) -> u32 {
    let mut squares = 0;

    for tree in get_trees(grid) {
        for x in 0..grid[0].len() {
            if x <= tree.x {
                continue;
            }
            if grid[tree.y][x] != '#' {
                continue;
            }

            let distance = x - tree.x;
            if tree.y + distance > grid.len() - 1 {
                continue;
            }
            if grid[tree.y + distance][x] != '#' {
                continue;
            }
            if grid[tree.y + distance][x - distance] != '#' {
                continue;
            }

            squares += 1;
        }
    }

    squares
}

fn count_em_all(grid: &[Vec<char>]) -> u32 {
    let mut squares = 0;

    for tree in get_trees(grid) {
        for y in 0..grid.len() {
            if y < tree.y {
                continue;
            }

            for x in 0..grid[0].len() {
                if x <= tree.x {
                    continue;
                }
                if grid[y][x] != '#' {
                    continue;
                }

                let distance_to_top_right = Vec2D {
                    x: x - tree.x,
                    y: y - tree.y,
                };

                if (tree.y + distance_to_top_right.x) >= grid.len() {
                    continue;
                }
                if tree.x < distance_to_top_right.y {
                    continue;
                }
                let bottom_left_position = Vec2D {
                    x: tree.x - distance_to_top_right.y,
                    y: tree.y + distance_to_top_right.x,
                };
                if grid[bottom_left_position.y][bottom_left_position.x] != '#' {
                    continue;
                }

                if (bottom_left_position.x + distance_to_top_right.x) >= grid[0].len() {
                    continue;
                }
                if (bottom_left_position.y + distance_to_top_right.y) >= grid.len() {
                    continue;
                }
                if grid[bottom_left_position.y + distance_to_top_right.y]
                    [bottom_left_position.x + distance_to_top_right.x]
                    != '#'
                {
                    continue;
                }

                squares += 1;
            }
        }
    }

    squares
}

#[allow(clippy::missing_panics_doc)]
pub fn solve() {
    let input = std::fs::read_to_string(crate::input_file_path())
        .expect("Failed to read input file")
        .split('\n')
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    println!("Part 1: {}", count_squares(&input));

    println!("Part 2: {}", count_em_all(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1_1() {
        let grid = vec![
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#'],
        ];
        assert_eq!(count_squares(&grid), 1);
    }

    #[test]
    fn test_1_2() {
        let grid = vec![
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#'],
        ];
        assert_eq!(count_squares(&grid), 30);
    }

    #[test]
    fn test_2_1() {
        let grid = vec![
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#'],
        ];
        assert_eq!(count_em_all(&grid), 1);
    }

    #[test]
    fn test_2_2() {
        let grid = vec![
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
        ];
        assert_eq!(count_em_all(&grid), 196);
    }
}
