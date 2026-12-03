//! Day 1: https://adventofcode.com/2026/day/1
//! Problem statement: puzzles/day01.md
use std::collections::HashMap;
use std::cmp::Reverse;

pub fn part1(input: &str) -> String {
    let mut pairs = prep_pairs(input);
    pairs.sort_by_key(|p| Reverse(p.1));
    let result: u32 = pairs[..3].iter().map(|(num, _count)| num).product();
    result.to_string()
}

fn prep_pairs(input: &str) -> Vec<(u32, usize)> {
    let nums: Vec<u32> = input.lines()
        .map(|l| l.trim().parse().unwrap())
        .collect();

    let mut counter: HashMap<u32, usize> = HashMap::new();
    for num in nums {
        *counter.entry(num).or_insert(0) += 1;
    }
    let pairs: Vec<(u32, usize)> = counter.into_iter().collect();
    pairs
}

pub fn part2(input: &str) -> String {
    let mut pairs = prep_pairs(input);
    pairs.sort_by_key(|p| p.1);
    let result: u32 = pairs[..3].iter().map(|(num, _count)| num).product();
    result.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the problem statement here.
    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), "186276");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), "193050");
    }
}
