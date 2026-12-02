fn _get_accessible_rolls(grid: &Vec<Vec<char>>) -> Vec<(usize, usize)> {
    let mut acc = vec![];
    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            let c = grid[row][col];
            if c == '@' {
                let mut neighbour_count = 0;
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let x = col as isize + dx;
                        let y = row as isize + dy;

                        if x < 0 || y < 0 || x >= grid.len() as isize || y >= grid[0].len() as isize
                        {
                            continue;
                        }

                        if grid[y as usize][x as usize] == '@' {
                            neighbour_count += 1;
                        }
                    }
                }
                if neighbour_count < 4 {
                    acc.push((row, col));
                }
            }
        }
    }
    acc
}

pub fn part1(input: &str) -> String {
    let input = input
        .lines()
        .map(|line| line.chars().collect())
        .collect::<Vec<Vec<char>>>();

    let acc = _get_accessible_rolls(&input);
    acc.len().to_string()
}

pub fn part2(input: &str) -> String {
    let mut input = input
        .lines()
        .map(|line| line.chars().collect())
        .collect::<Vec<Vec<char>>>();

    let mut sum = 0;
    loop {
        let acc = _get_accessible_rolls(&input);
        if acc.len() == 0 {
            break;
        }
        sum += acc.len();
        for (row, col) in acc {
            input[row][col] = '.';
        }
    }

    sum.to_string()
}

pub fn day4() {
    println!("---- 2025 DAY 4 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n.@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "13");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "43");
    }
}
