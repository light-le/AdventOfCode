use std::{collections::HashMap, fs::read_to_string};

fn parse_orders(orderings: &str) -> Vec<(&str, &str)> {
    let mut rules = Vec::new();

    for line in orderings.split("\n") {
        let (left, right_bar) = line.split_at(line.find("|").unwrap());
        let right = &right_bar[1..];

        rules.push((left, right));
    }

    rules
}

fn index_print(printing: &str) -> HashMap<&str, u16> {
    let mut print_index: HashMap<&str, u16> = HashMap::new();

    for (i, key) in printing.split(",").enumerate() {
        print_index.insert(key, i as u16);
    }
    print_index
}

fn parse_prints(printings: &str) -> Vec<HashMap<&str, u16>> {
    let mut prints = Vec::new();

    for printing in printings.split("\n") {
        prints.push(index_print(printing));
    }
    prints
}

fn main() {
    let day5 = read_to_string("input/day5.txt").expect("could not read file");
    let mut sections = day5.split("\n\n");

    let Some(orderings) = sections.next() else {return};
    let Some(printings) = sections.next() else {return};

    let order_rules = parse_orders(orderings);
    let prints = parse_prints(printings);
    
    let mut p1_sum: u16 = 0;

    for print in &prints {
        let good = check_printp1(&order_rules, &print);
        if good {
            p1_sum += find_key_with_middle_value(print);
        }
    }
    println!("part1 answer is {p1_sum}");

    let mut p2_sum: u16 = 0;
    for print in &prints {
        p2_sum += check_printp2(&order_rules, &print, 0);
    }
    println!("part2 answer is {p2_sum}");

}

fn find_key_with_middle_value(print: &HashMap<&str, u16>) -> u16 {
    let middle_key = print.len()/2;
    let mut answer: u16 = 0;
    for (num, index) in print {
        if *index == middle_key as u16 {
            answer = num.parse::<u16>().expect("could not parse number");
            break;
        }
    }
    answer
}

fn check_printp1(order_rules: &Vec<(&str, &str)>, print: &HashMap<&str, u16>) -> bool {
    let mut good: bool = true;
    for rule in order_rules {
        let (left, right) = rule;
        if print.get(left).copied().unwrap_or(0) > print.get(right).copied().unwrap_or(1000) {
            good = false;
            break;
        }
    }
    good
}

fn check_printp2(order_rules: &Vec<(&str, &str)>, print: &HashMap<&str, u16>, layer: u8) -> u16 {
    let mut middle: u16 = 0;
    for rule in order_rules {
        let (left, right) = rule;
        if print.get(left).copied().unwrap_or(0) > print.get(right).copied().unwrap_or(1000) {
            let mut new_print = print.clone();
            *new_print.entry(left).or_default() = print.get(right).copied().unwrap();
            *new_print.entry(right).or_default() = print.get(left).copied().unwrap();
            middle = check_printp2(&order_rules, &new_print, layer+1);
            break;
        }
    }
    if middle == 0 && layer > 0 {
        middle = find_key_with_middle_value(print);
    }
    middle
}