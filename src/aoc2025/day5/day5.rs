fn _merge_ranges(ranges: &Vec<(u64, u64)>) -> Vec<(u64, u64)> {
    let mut merged: Vec<(u64, u64)> = vec![];
    for range in ranges.iter() {
        if merged.len() == 0 {
            merged.push(*range);
            continue;
        }
        let last = merged.last_mut().unwrap();
        if range.0 <= last.1 + 1 {
            if range.1 > last.1 {
                last.1 = range.1;
            }
        } else {
            merged.push(*range);
        }
    }
    merged
}

pub fn part1(input: &str) -> String {
    #[derive(Debug)]
    enum ReadType {
        RANGE,
        ID,
    }
    let mut read_type = ReadType::RANGE;
    let mut ranges: Vec<(u64, u64)> = vec![];
    let mut ids: Vec<u64> = vec![];
    let mut count = 0;

    for line in input.lines() {
        if line.len() == 0 {
            read_type = ReadType::ID;
            continue;
        };
        match read_type {
            ReadType::RANGE => {
                let (start, end) = line.split_once("-").unwrap();
                let start = start.parse::<u64>().unwrap();
                let end = end.parse::<u64>().unwrap();
                ranges.push((start, end));
            }
            ReadType::ID => {
                let _id = line.parse::<u64>().unwrap();
                ids.push(_id);
            }
        }
    }

    ranges.sort_by(|a, b| a.0.cmp(&b.0));
    let ranges = _merge_ranges(&ranges);
    for id in ids {
        let mut l: i32 = 0;
        let mut r: i32 = ranges.len() as i32 - 1;
        while l <= r {
            let m = (l + r) / 2;
            if id >= ranges[m as usize].0 && id <= ranges[m as usize].1 {
                count += 1;
                break;
            } else if id < ranges[m as usize].0 {
                r = m - 1;
            } else if id > ranges[m as usize].1 {
                l = m + 1;
            }
        }
    }

    count.to_string()
}

pub fn part2(input: &str) -> String {
    let mut ranges: Vec<(u64, u64)> = vec![];
    for line in input.lines() {
        if line.len() == 0 {
            break;
        }

        let (start, end) = line.split_once("-").unwrap();
        let start = start.parse::<u64>().unwrap();
        let end = end.parse::<u64>().unwrap();
        ranges.push((start, end));
    }

    ranges.sort_by(|a, b| a.0.cmp(&b.0));
    let ranges = _merge_ranges(&ranges);
    let mut count = 0;
    for range in ranges {
        count += range.1 - range.0 + 1
    }

    count.to_string()
}

pub fn day5() {
    println!("---- 2025 DAY 5 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "3");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "14");
    }
}
