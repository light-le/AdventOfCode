use std::fs::read_to_string;
use regex::Regex;

fn main() {
    let day3 = read_to_string("input/day3.txt").expect("could not read files");

    let p1_sum = sum_regex(&day3);
    
    
    println!("part1 answer is {p1_sum}");
    
    let dore = Regex::new("do\\(\\)(.*?)don't\\(\\)").unwrap();
    
    
    let modified = (String::from("do()") + &day3 + "do()").replace('\n', "");
    
    let results: Vec<&str> = dore.find_iter(&modified).map(|m| m.as_str()).collect();
    
    
    let mut p2_sum = 0;
    for text in results {
        p2_sum += sum_regex(&String::from(text));
    }
    println!("part2 answer is {p2_sum}");

}

fn sum_regex(day3: &String) -> i32 {
    let mut regex_sum = 0;
    let rep1 = Regex::new("mul\\(([0-9]+),([0-9]+)\\)").unwrap();
    
    for (_, [left, right]) in rep1.captures_iter(&day3).map(|c| c.extract()) {
        let left_number: i32 = left.parse().expect("could not parse left number");
        let right_number: i32 = right.parse().expect("Could not read right number");
    
        regex_sum += left_number*right_number;
    }
    regex_sum
}