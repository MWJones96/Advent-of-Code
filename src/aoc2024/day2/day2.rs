#[derive(Clone, Copy, Debug, PartialEq)]
enum Dir {
    Inc,
    Dec,
}

fn is_valid_report(report: &Vec<u32>, skips: i32, prev: u32, idx: usize, dir: Dir) -> bool {
    if skips < 0 {
        return false;
    }

    if idx == report.len() {
        return true;
    }

    let cont = match dir {
        Dir::Inc => report[idx] > prev && report[idx] - prev <= 3,
        Dir::Dec => report[idx] < prev && prev - report[idx] <= 3,
    };

    if !cont {
        return is_valid_report(report, skips - 1, prev, idx + 1, dir);
    }

    let mut res = is_valid_report(report, skips, report[idx], idx + 1, dir);

    if idx == 0 {
        res = res
            || match dir {
                Dir::Inc => is_valid_report(report, skips - 1, report[idx + 1] - 1, idx + 1, dir),
                Dir::Dec => is_valid_report(report, skips - 1, report[idx + 1] + 1, idx + 1, dir),
            };
    } else {
        res = res || is_valid_report(report, skips - 1, prev, idx + 1, dir);
    }

    return res;
}

pub fn part1(input: &str) -> String {
    let mut safe = 0;

    for line in input.lines() {
        let report: Vec<_> = line.split(" ").collect();
        let report: Vec<u32> = report.iter().map(|n| n.parse::<u32>().unwrap()).collect();
        if is_valid_report(&report, 0, report[0] - 1, 0, Dir::Inc)
            || is_valid_report(&report, 0, report[0] + 1, 0, Dir::Dec)
        {
            safe += 1;
        }
    }
    safe.to_string()
}

pub fn part2(input: &str) -> String {
    let mut safe = 0;
    for line in input.lines() {
        let report: Vec<_> = line.split(" ").collect();
        let report: Vec<u32> = report.iter().map(|n| n.parse::<u32>().unwrap()).collect();
        if is_valid_report(&report, 1, report[0] - 1, 0, Dir::Inc)
            || is_valid_report(&report, 1, report[0] + 1, 0, Dir::Dec)
        {
            safe += 1;
        }
    }
    safe.to_string()
}

pub fn day2() {
    println!("---- 2024 DAY 2 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "2");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "4");
    }
}
