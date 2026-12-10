//! Day 4: https://adventofcode.com/2026/day/4
//! Problem statement: puzzles/day04.md

pub fn part1(input: &str) -> String {
    let mut total: usize = 0;

    for line in input.lines() {
        for n in 1..(line.len()+1) {
            let mut all_good = true;
            for i in 0..n {
                let mut col = line
                    .bytes()
                    .skip(i).step_by(n)
                    .filter(|&c| c!=b'?');

                let all_same = match col.next() {
                    Some(first) => col.all(|b| b == first),
                    None => true,
                };

                if !all_same {
                    all_good = false;
                    break;
                }
            }
            if all_good {
                total += n;
                break;
            }
        }
    }
    total.to_string()
}

pub fn part2(input: &str) -> String {
    let input2 = input.replace("\n", "");
    part1(&input2)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the problem statement here.
    const EXAMPLE1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE1), "16");
    }

    const EXAMPLE2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE2), "16");
    }
}
