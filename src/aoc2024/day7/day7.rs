fn is_valid(nums: &Vec<u64>, idx: usize, int_num: u64, target_num: u64) -> bool {
    if idx == nums.len() {
        return int_num == target_num;
    }
    if int_num > target_num {
        return false;
    }

    is_valid(nums, idx + 1, int_num * nums[idx], target_num)
        || is_valid(nums, idx + 1, int_num + nums[idx], target_num)
}

fn is_valid2(nums: &Vec<u64>, idx: usize, int_num: u64, target_num: u64) -> bool {
    if idx == nums.len() {
        return int_num == target_num;
    }
    if int_num > target_num {
        return false;
    }

    let num_len = nums[idx].to_string().len();

    is_valid2(nums, idx + 1, int_num * nums[idx], target_num)
        || is_valid2(nums, idx + 1, int_num + nums[idx], target_num)
        || is_valid2(
            nums,
            idx + 1,
            int_num * 10u64.pow(num_len as u32) + nums[idx],
            target_num,
        )
}

pub fn part1(input: &str) -> String {
    let mut sum: u64 = 0;
    for line in input.lines() {
        let (target, nums) = line.split_once(":").unwrap();
        let target = target.parse::<u64>().unwrap();
        let nums = nums.trim();
        let nums: Vec<u64> = nums.split(" ").map(|n| n.parse::<u64>().unwrap()).collect();
        if is_valid(&nums, 1, nums[0], target) {
            sum += target;
        }
    }

    sum.to_string()
}

pub fn part2(input: &str) -> String {
    let mut sum: u64 = 0;
    for line in input.lines() {
        let (target, nums) = line.split_once(":").unwrap();
        let target = target.parse::<u64>().unwrap();
        let nums = nums.trim();
        let nums: Vec<u64> = nums.split(" ").map(|n| n.parse::<u64>().unwrap()).collect();
        if is_valid2(&nums, 1, nums[0], target) {
            sum += target;
        }
    }

    sum.to_string()
}

pub fn day7() {
    println!("---- 2024 DAY 7 ----");
    crate::run(include_str!("input.txt"), &[part1, part2]);
    println!("");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "3749");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "11387");
    }
}
