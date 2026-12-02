pub fn part1(input: &str) -> String {
    fn dfs(
        grid: &Vec<Vec<char>>,
        word: &str,
        idx: usize,
        grid_pos: (isize, isize),
        dir: (isize, isize),
    ) -> u64 {
        if idx >= word.len() {
            return 1;
        }
        if grid_pos.0 < 0 || grid_pos.0 >= grid.len() as isize {
            return 0;
        }
        if grid_pos.1 < 0 || grid_pos.1 >= grid[0].len() as isize {
            return 0;
        }

        if grid[grid_pos.0 as usize][grid_pos.1 as usize] == word.chars().nth(idx).unwrap() {
            return dfs(
                grid,
                word,
                idx + 1,
                (grid_pos.0 + dir.0, grid_pos.1 + dir.1),
                dir,
            );
        }

        return 0;
    }

    let word = "XMAS";
    let mut sum = 0;
    let mut grid: Vec<Vec<char>> = vec![];
    for line in input.lines() {
        grid.push(line.chars().collect::<Vec<char>>());
    }
    for row in 0..grid.len() {
        for col in 0..grid[0].len() {
            sum += dfs(&grid, word, 0, (row as isize, col as isize), (1, 0))
                + dfs(&grid, word, 0, (row as isize, col as isize), (-1, 0))
                + dfs(&grid, word, 0, (row as isize, col as isize), (0, 1))
                + dfs(&grid, word, 0, (row as isize, col as isize), (0, -1))
                + dfs(&grid, word, 0, (row as isize, col as isize), (1, 1))
                + dfs(&grid, word, 0, (row as isize, col as isize), (-1, -1))
                + dfs(&grid, word, 0, (row as isize, col as isize), (1, -1))
                + dfs(&grid, word, 0, (row as isize, col as isize), (-1, 1))
        }
    }
    sum.to_string()
}

pub fn part2(input: &str) -> String {
    let mut grid: Vec<Vec<char>> = vec![];
    let mut sum = 0;
    for line in input.lines() {
        grid.push(line.chars().collect::<Vec<char>>());
    }
    for row in 0..grid.len() - 2 {
        for col in 0..grid.len() - 2 {
            let word1 = format!(
                "{}{}{}",
                grid[row][col],
                grid[row + 1][col + 1],
                grid[row + 2][col + 2]
            );
            let word2 = format!(
                "{}{}{}",
                grid[row][col + 2],
                grid[row + 1][col + 1],
                grid[row + 2][col]
            );
            if (word1 == "MAS" || word1 == "SAM") && (word2 == "MAS" || word2 == "SAM") {
                sum += 1;
            }
        }
    }
    sum.to_string()
}

pub fn day4() {
    println!("---- 2024 DAY 4 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "18");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "9");
    }
}
