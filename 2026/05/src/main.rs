use std::collections::HashSet;

use regex::Regex;

#[derive(Copy, Clone)]
enum Button {
    Push(i32),
    Mul(i32),
    Div(i32),
    Set(i32, i32),
    Oct,
    Bksp,
}

impl Button {
    fn process(&self, value: i32) -> i32 {
        let res = match *self {
            Button::Push(op) => value * 10 + op,
            Button::Mul(op) => value * op,
            Button::Div(op) => value / op,
            Button::Set(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse::<i32>()
                .unwrap(),
            Button::Oct => str::parse(&format!("{value:o}")).unwrap(),
            Button::Bksp => value / 10,
        };

        if res > 9999 { value } else { res }
    }
}

struct Input {
    buttons: Vec<Button>,
}

fn parse() -> Input {
    let re = Regex::new(r"\d+").unwrap();

    Input {
        buttons: include_str!("input.txt")
            .split_whitespace()
            .map(|pattern| {
                let nums: Vec<i32> = re
                    .find_iter(pattern)
                    .map(|m| m.as_str().parse().unwrap())
                    .collect();

                match pattern {
                    "[oct]" => Button::Oct,
                    "[bksp]" => Button::Bksp,
                    _ if pattern.contains("->") => Button::Set(nums[0], nums[1]),
                    _ if pattern.starts_with("[*") => Button::Mul(nums[0]),
                    _ if pattern.starts_with("[/") => Button::Div(nums[0]),
                    _ => Button::Push(nums[0]),
                }
            })
            .collect(),
    }
}

fn part1(input: &Input) -> i32 {
    let mut values = HashSet::new();
    values.insert(0);

    let mut queue = vec![0];
    for _ in 0..3 {
        for value in &queue.clone() {
            for button in &input.buttons {
                let next = button.process(*value);
                if !values.contains(&next) {
                    values.insert(next);
                    queue.push(next);
                }
            }
        }
    }

    values.into_iter().sum()
}

fn part2(input: &Input) -> i32 {
    let mut values = HashSet::new();
    values.insert(0);

    let mut queue = vec![0];

    while let Some(value) = queue.pop() {
        for button in &input.buttons {
            let next = button.process(value);
            if !values.contains(&next) {
                values.insert(next);
                queue.push(next);
            }
        }
    }

    values.into_iter().sum()
}

fn main() {
    let input = parse();
    println!("The solution to part 1 is {}.", part1(&input));
    println!("The solution to part 2 is {}.", part2(&input));
}
