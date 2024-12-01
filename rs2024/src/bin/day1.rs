use std::{collections::HashMap, fs::read_to_string};

fn main() {
    let day1 = read_to_string("input/day1.txt").expect("could not read file");
    let mut numbers = day1.split_ascii_whitespace();

    let mut left_array: Vec<i32> = Vec::new();
    let mut right_array: Vec<i32> = Vec::new();

    let mut left_right: i8 = 1;
    while let Some(num) = numbers.next() {
        if left_right == 1 {
            left_array.push(num.parse().expect("could not convert str to u16"));
        } else {
            right_array.push(num.parse().expect("could not convert &str to u16"));
        }
        left_right *= -1
    }

    let mut sum_part1: i32 = 0;

    left_array.sort();
    right_array.sort();
    
    let mut zipped_array = left_array.iter().zip(right_array.iter());

    while let Some((left, right)) = zipped_array.next() {
        sum_part1 += (left - right).abs();
    }

    println!("part1 answer is {sum_part1}");

    let mut right_counter: HashMap<i32, usize> = HashMap::new();
    for right_num in right_array {
        let count = right_counter.entry(right_num).or_insert(0);
        *count += 1;
    }

    let mut sum_part2: i32 = 0;
    for (right_num, right_count) in right_counter {
        if left_array.contains(&right_num) {
            sum_part2 += right_num*right_count as i32;
        }
    }
    println!("part2 answer is {sum_part2}")

}