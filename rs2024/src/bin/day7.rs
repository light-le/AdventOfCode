use std::{collections::HashSet, fs::read_to_string, hash::Hash};

fn is_calibrated_p1(total: u64, seq: &Vec<&str>) -> bool{
    let mut all_totals: HashSet<u64> = HashSet::new();


    for num in seq {
        let number: u64 = num.parse().expect("could not parse number in seq");
        if all_totals.len() == 0 {
            all_totals.insert(number);
            continue;
        }

        let mut new_totals: HashSet<u64> = HashSet::new();
        for current_total in all_totals.drain() {
            new_totals.insert(current_total*number);
            new_totals.insert(current_total+number);
        }
        for new_total in new_totals.drain() {
            all_totals.insert(new_total);
        }
    }
    all_totals.contains(&total)
}

fn is_calibrated_p2(total: u64, seq: &Vec<&str>) -> bool {
    let mut all_totals: HashSet<u64> = HashSet::new();
    
    for num in seq {
        let number: u64 = num.parse().expect("could not parse number in seq");
        if all_totals.len() == 0 {
            all_totals.insert(number);
            continue;
        }
        
        let mut new_totals: HashSet<u64> = HashSet::new();
        for current_total in all_totals.drain() {
            if current_total > total {
                continue;
            }
            new_totals.insert(current_total*number);
            new_totals.insert(current_total+number);
            new_totals.insert((current_total.to_string() + num).parse().expect("could not parse"));
        }
        for new_total in new_totals.drain() {
            all_totals.insert(new_total);
        }
    }
    all_totals.contains(&total)
}

fn main() {
    let day7 = read_to_string("input/day7.txt").expect("could not read file");
    let lines = day7.split("\n");

    let mut p1_sum: u64 = 0;
    let mut p2_sum: u64 = 0;

    for (l, line) in lines.enumerate() {
        let mut left_right = line.split(": ");
        let total: u64 = left_right.next().unwrap().parse().expect("could not parse total");

        let seq: Vec<&str> = left_right.next().unwrap().trim().split_ascii_whitespace().collect();

        p1_sum += if is_calibrated_p1(total, &seq) {total} else {0};
        p2_sum += if is_calibrated_p2(total, &seq) {total} else {0};

        // println!("finished {l}th line {}%", (l+1)*100/850);
    }

    println!("part1 answer is {p1_sum}");
    println!("part2 answer is {p2_sum}");

}