use std::collections::HashMap;

struct Input {
    freq: Vec<(u32, u8)>,
}

fn parse() -> Input {
    let mut freq = HashMap::new();
    for id in include_str!("input.txt")
        .lines()
        .map(|n| n.parse::<u32>().unwrap())
    {
        *freq.entry(id).or_insert(0) += 1;
    }
    let mut freq: Vec<_> = freq.into_iter().collect();
    freq.sort_by(|a, b| b.1.cmp(&a.1));
    Input { freq }
}

fn part1(input: &Input) -> u32 {
    input.freq.iter().map(|(a, _)| a).take(3).product()
}

fn part2(input: &Input) -> u32 {
    input.freq.iter().rev().map(|(a, _)| a).take(3).product()
}

fn main() {
    let input = parse();
    println!("The solution to part 1 is {}.", part1(&input));
    println!("The solution to part 2 is {}.", part2(&input));
}
