//! Day 3: https://adventofcode.com/2026/day/3
//! Problem statement: puzzles/day03.md

use std::{cmp::min, collections::HashSet};

pub fn part1(input: &str) -> String {
    let (height, width, trees) = prepare(input);
    let mut square_count: u32 = 0;
    for (tree_x, tree_y) in trees.clone() {
        for size in 1..min(width - tree_x, height - tree_y) {
            if trees.contains(&(tree_x + size, tree_y))
                && trees.contains(&(tree_x, tree_y + size))
                && trees.contains(&(tree_x + size, tree_y + size))
            {
                square_count += 1;
            }
        }
    }
    square_count.to_string()
}

fn prepare(input: &str) -> (usize, usize, HashSet<(usize, usize)>) {
    let lines: Vec<&str> = input.split_whitespace().collect();
    let height: usize = lines.len();
    let width: usize = lines[0].len();

    let mut trees: HashSet<(usize, usize)> = HashSet::new();
    for (y, line) in lines.iter().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.insert((x, y));
            }
        }
    }
    (height, width, trees)
}

pub fn part2(input: &str) -> String {
    let (height, width, trees) = prepare(input);
    let mut rsquare_count: u32 = 0;
    for (tree_x, tree_y) in trees.clone() {
        for xsize in 1..(width-tree_x) {
            for ysize in 0..(height-tree_y) {
                if  trees.contains(&(tree_x + xsize, tree_y + ysize)) &&
                    tree_x >= ysize && 
                    trees.contains(&(tree_x-ysize, tree_y+xsize)) &&
                    trees.contains(&(tree_x-ysize+xsize, tree_y+xsize+ysize)) {
                        rsquare_count += 1;
                    }
            }
        }
    }

    rsquare_count.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the example from the problem statement here.
    const EXAMPLE: &str = "\
";

    #[test]
    fn part1_example() {
        for map in vec![
            "\n
                #...#
                .....
                .....
                .....
                #...#",
            "\n
                .#..#
                .....
                .....
                .#..#
                .....",
            "\n
                .....
                .....
                .##..
                .##..
                .....",
            "\n
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#",
        ] {
            assert_eq!(part1(map), "1");
        }

        for map2 in vec![
            "\n
                #..#
                .##.
                .##.
                #..#",
            "\n
                #...#
                .....
                ..#.#
                .....
                #.#.#",
            "\n
                #...#..
                .......
                ..#...#
                .......
                #...#..
                .......
                ..#...#",
            "\n
                .##..
                .##.#
                .....
                #.##.
                ..##.",
        ] {
            assert_eq!(part1(map2), "2");
        }

        assert_eq!(
            part1(
                "\n
            #.#.#
            .....
            #.#.#
            .....
            #.#.#"
            ),
            "5"
        );

        assert_eq!(
            part1(
                "\n
            #####
            #####
            #####
            #####
            #####"
            ),
            "30"
        );
    }

    #[test]
    fn part2_example() {
        for map in vec![
            "\n
                #...#
                .....
                .....
                .....
                #...#",
            "\n
                .#...
                ....#
                .....
                #....
                ...#.",
            "\n
                ..#..
                .....
                #...#
                .....
                ..#..",
            "\n
                ....#..
                .......
                #......
                .......
                ......#
                .......
                ..#....",
        ] {
            assert_eq!(part2(map), "1");
        }

        assert_eq!(
            part2("\n
                #..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#"
            ), "6");

        assert_eq!(
            part2("\n
                ..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#.."
            ), "6");

        assert_eq!(
            part2("\n
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#"
            ), "5");
        
        assert_eq!(
            part2("\n
                #######
                #######
                #######
                #######
                #######
                #######
                #######"
            ), "196");
    }
}
