use std::collections::HashSet;

pub fn part1(input: &str) -> String {
    let mut squares: u64 = 0;
    let ROWS = input.lines().count();
    let COLS = input.lines().last().unwrap().chars().count();
    let mut seen: HashSet<(usize, usize)> = HashSet::new();

    for (row_i, row) in input.lines().enumerate() {
        for (col_i, ch) in row.chars().enumerate() {
            if ch == '#' {
                seen.insert((row_i, col_i));
            }
        }
    }

    for &(row, col) in seen.iter() {
        let mut size = 1;
        while row + size < ROWS && col + size < COLS {
            if seen.contains(&(row + size, col))
                && seen.contains(&(row, col + size))
                && seen.contains(&(row + size, col + size))
            {
                squares += 1;
            }

            size += 1;
        }
    }

    squares.to_string()
}

pub fn part2(_input: &str) -> String {
    "not implemented yet".to_string()
}

pub fn day3() {
    println!("---- 2026 DAY 3 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1(include_str!("test_input1.txt")), "1");
        assert_eq!(part1(include_str!("test_input2.txt")), "1");
        assert_eq!(part1(include_str!("test_input3.txt")), "1");
        assert_eq!(part1(include_str!("test_input4.txt")), "1");

        assert_eq!(part1(include_str!("test_input5.txt")), "2");
        assert_eq!(part1(include_str!("test_input6.txt")), "2");
        assert_eq!(part1(include_str!("test_input7.txt")), "2");
        assert_eq!(part1(include_str!("test_input8.txt")), "2");

        assert_eq!(part1(include_str!("test_input9.txt")), "5");
        assert_eq!(part1(include_str!("test_input10.txt")), "30");
    }
}
