use std::{collections::HashMap, fs::read_to_string};

use regex::Regex;

struct Matrix {
    a: i64,
    b: i64,
    c: i64,
    d: i64,
}

impl Matrix {
    fn det(self) -> i64 {
        self.a*self.d-self.b*self.c
    }

    fn solve(self, vec: (i64, i64)) -> (i64, i64) {
        let (x, y) = vec;
        let upper = x*self.d - y*self.b;
        let lower = -x*self.c + y*self.a;
        let det = self.det();

        if upper % det == 0 && lower % det == 0 {
            (upper / det, lower / det)
        } else {
            (-1, -1)
        }
    }
}

fn solve_part1_2(games: &[HashMap<char, (i64, i64)>], adder: i64) -> i64 {
    let mut cost = 0;

    for game in games {
        let mat = Matrix{
            a: game.get(&'A').unwrap().0,
            b: game.get(&'B').unwrap().0,
            c: game.get(&'A').unwrap().1,
            d: game.get(&'B').unwrap().1,
        };

        let (buta, butb) = mat.solve((game.get(&'e').unwrap().0 + adder, game.get(&'e').unwrap().1 + adder));

        if 0 <= buta && 0<=butb {
            cost += 3*buta + butb;
        }
    }

    cost
}


fn main() {
    let day13 = read_to_string("input/day13.txt").expect("could not read file");
    let sections = day13.split("\n\n");

    let games = parse_sections(sections);

    println!("part1 answer is {}", solve_part1_2(&games, 0));
    println!("part2 answer is {}", solve_part1_2(&games, 10000000000000));

}

fn parse_sections(sections: std::str::Split<'_, &str>) -> Vec<HashMap<char, (i64, i64)>> {
    let mut games: Vec<HashMap<char, (i64, i64)>> = Vec::new();

    let re = Regex::new(r"(?m)^.*([ABe]):.*X[+=](\d+), Y[+=](\d+)$").unwrap();
    for section in sections  {
        let mut game: HashMap<char, (i64, i64)> = HashMap::new();

        for (_, [label, x, y]) in re.captures_iter(section).map(|c| c.extract()) {
            game.insert(label.chars().next().expect("string is empty"),
                        (x.parse().expect("could not parse to number"), y.parse().expect("could not parse")));
        }
        games.push(game);
    }
    games

}


#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::{parse_sections, solve_part1_2};

    #[test]
    fn test_parser () {
        let input = "Button A: X+94, Y+34\nButton B: X+22, Y+67\nPrize: X=8400, Y=5400\n\nButton A: X+26, Y+66\nButton B: X+67, Y+21\nPrize: X=12748, Y=12176\n\nButton A: X+17, Y+86\nButton B: X+84, Y+37\nPrize: X=7870, Y=6450\n\nButton A: X+69, Y+23\nButton B: X+27, Y+71\nPrize: X=18641, Y=10279";
        let games = parse_sections(input.split("\n\n"));
        assert_eq!(games, vec![
            HashMap::from([
                ('A', (94, 34)),
                ('B', (22, 67)),
                ('e', (8400, 5400)),
            ]),
            HashMap::from([
                ('A', (26, 66)),
                ('B', (67, 21)),
                ('e', (12748, 12176)),
            ]),
            HashMap::from([
                ('A', (17, 86)),
                ('B', (84, 37)),
                ('e', (7870, 6450)),
            ]),
            HashMap::from([
                ('A', (69, 23)),
                ('B', (27, 71)),
                ('e', (18641, 10279)),
            ])
        ]);

        assert_eq!(solve_part1_2(&games, 0), 480);
    }
}