use std::fs::read_to_string;

fn main() {
    let day2 = read_to_string("input/day2.txt").expect("could not read file");
    let lines = day2.split("\n");

    let mut p1_safe_count: u16 = 0;
    for line in lines.clone() {
        let nums = line.split_ascii_whitespace().collect();

        let safe_report = is_safe(nums);
        p1_safe_count += safe_report as u16;
    }
    println!("part1 answer is {p1_safe_count}");

    let mut p2_safe_count: u16 = 0;
    for line in lines.clone() {
        let nums: Vec<&str> = line.split_ascii_whitespace().collect();
        let length = nums.len();
        if is_safe(nums.clone()) == 1 {
            p2_safe_count += 1;
            continue;
        }

        // let safe_report = 0;
        // let mut unsafe_allowed = 1;

        for n in 0..length {
            let mut new_nums = nums.clone();
            new_nums.remove(n);
            if is_safe(new_nums) == 1 {
                p2_safe_count += 1;
                break;
            }
        }

    }
    println!("part2 answer is {p2_safe_count}");

}

fn is_safe(nums: Vec<&str>) -> u8 {
    let mut safe_report: u8 = 1;
    let mut diff: i16 = 0;
    let mut prv_num: i16 = 0;

    for num in nums {
        let number: i16 = num.parse().expect("could not convert to u16");
        if prv_num == 0 {
            prv_num = number;
            continue;
        }

        let new_diff: i16 = number - prv_num;
        if new_diff == 0 {
            safe_report = 0;
            break
        } else if diff < 0 && new_diff > 0 {
            safe_report = 0;
            break;
        } else if diff > 0 && new_diff < 0 {
            safe_report = 0;
            break;
        } else if new_diff > 3 {
            safe_report = 0;
            break;
        } else if new_diff < -3 {
            safe_report = 0;
            break;
        }
        prv_num = number;
        diff = new_diff;
    }
    safe_report
}