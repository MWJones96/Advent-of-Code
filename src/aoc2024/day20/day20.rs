use core::time;
use std::collections::HashMap;

fn dfs(
    grid: &Vec<&str>,
    seen: &mut HashMap<(usize, usize), usize>,
    row: usize,
    col: usize,
    depth: usize,
) {
    if grid[row].chars().nth(col).unwrap() == '#' {
        return;
    }
    if seen.contains_key(&(row, col)) {
        return;
    }

    seen.insert((row, col), depth);

    dfs(grid, seen, row + 1, col, depth + 1);
    dfs(grid, seen, row - 1, col, depth + 1);
    dfs(grid, seen, row, col + 1, depth + 1);
    dfs(grid, seen, row, col - 1, depth + 1);
}

pub fn part1(input: &str) -> String {
    solve1(input, 100)
}

fn solve1(input: &str, threshold: i64) -> String {
    let grid: Vec<&str> = input.split("\n").collect();
    let mut skips: u64 = 0;
    let mut seen: HashMap<(usize, usize), usize> = HashMap::new();
    for (row_i, row) in grid.iter().enumerate() {
        for (col_i, col) in row.chars().enumerate() {
            if col == 'E' {
                dfs(&grid, &mut seen, row_i, col_i, 0);
                break;
            }
        }
    }

    for (row, col) in seen.keys() {
        let dist_to_end = *seen.get(&(*row, *col)).unwrap();
        if *row >= 2 && seen.contains_key(&(row - 2, *col)) {
            let skip_dist = 2 + seen.get(&(row - 2, *col)).unwrap();
            let timesave = dist_to_end as i64 - skip_dist as i64;
            if timesave >= threshold {
                skips += 1;
            }
        }
        if seen.contains_key(&(row + 2, *col)) {
            let skip_dist = 2 + seen.get(&(row + 2, *col)).unwrap();
            let timesave = dist_to_end as i64 - skip_dist as i64;
            if timesave >= threshold {
                skips += 1;
            }
        }
        if *col >= 2 && seen.contains_key(&(*row, col - 2)) {
            let skip_dist = 2 + seen.get(&(*row, col - 2)).unwrap();
            let timesave = dist_to_end as i64 - skip_dist as i64;
            if timesave >= threshold {
                skips += 1;
            }
        }
        if seen.contains_key(&(*row, col + 2)) {
            let skip_dist = 2 + seen.get(&(*row, col + 2)).unwrap();
            let timesave = dist_to_end as i64 - skip_dist as i64;
            if timesave >= threshold {
                skips += 1;
            }
        }
    }
    skips.to_string()
}

pub fn part2(input: &str) -> String {
    solve2(input, 100)
}

fn solve2(input: &str, threshold: i64) -> String {
    let grid: Vec<&str> = input.split("\n").collect();
    let mut skips: u64 = 0;
    let mut seen: HashMap<(usize, usize), usize> = HashMap::new();
    for (row_i, row) in grid.iter().enumerate() {
        for (col_i, col) in row.chars().enumerate() {
            if col == 'E' {
                dfs(&grid, &mut seen, row_i, col_i, 0);
                break;
            }
        }
    }
    for k1 in seen.keys() {
        for k2 in seen.keys() {
            let row_diff = k1.0.abs_diff(k2.0);
            let col_diff = k1.1.abs_diff(k2.1);
            let diff = row_diff + col_diff;
            if diff <= 20 {
                let dist_to_end = *seen.get(k1).unwrap();
                let skip_dist = diff + *seen.get(k2).unwrap();
                let timesave = dist_to_end as i64 - skip_dist as i64;
                if timesave >= threshold {
                    skips += 1;
                }
            }
        }
    }
    skips.to_string()
}

pub fn day20() {
    println!("---- 2024 DAY 20 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###############
#...#...#.....#
#.#.#.#.#.###.#
#S#...#.#.#...#
#######.#.#.###
#######.#.#...#
#######.#.###.#
###..E#...#...#
###.#######.###
#...###...#...#
#.#####.#.###.#
#.#...#.#.#...#
#.#.#.#.#.#.###
#...#...#...###
###############
";

    #[test]
    fn part1_example() {
        assert_eq!(solve1(EXAMPLE, 64), "1");
        assert_eq!(solve1(EXAMPLE, 20), "5");
    }

    #[test]
    fn part2_example() {
        assert_eq!(solve2(EXAMPLE, 76), "3");
        assert_eq!(solve2(EXAMPLE, 50), "285");
    }
}
