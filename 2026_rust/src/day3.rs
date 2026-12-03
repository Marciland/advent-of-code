struct Position2D {
    x: usize,
    y: usize,
}

fn count_squares(grid: &[Vec<char>]) -> u32 {
    let mut squares = 0;

    let mut tree_positions = Vec::new();
    for (y, line) in grid.iter().enumerate() {
        for (x, char) in line.iter().enumerate() {
            if *char == '#' {
                tree_positions.push(Position2D { x, y });
            }
        }
    }

    for tree in tree_positions {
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

#[allow(clippy::missing_panics_doc)]
pub fn solve() {
    let input = std::fs::read_to_string(crate::input_file_path())
        .expect("Failed to read input file")
        .split('\n')
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    println!("Part 1: {:?}", count_squares(&input));

    println!("Part 2: ");
}
