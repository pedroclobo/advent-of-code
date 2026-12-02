use std::assert_eq;
use std::collections::HashMap;

#[derive(PartialEq, Hash, Eq, Clone, Copy)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

const WAYPOINTS: [Waypoint; 6] = [
    Waypoint::Red,
    Waypoint::Orange,
    Waypoint::Yellow,
    Waypoint::Green,
    Waypoint::Blue,
    Waypoint::Violet,
];

impl Waypoint {
    fn furthest(&self) -> [Self; 6] {
        match self {
            Waypoint::Red => [
                Waypoint::Red,
                Waypoint::Violet,
                Waypoint::Blue,
                Waypoint::Green,
                Waypoint::Yellow,
                Waypoint::Orange,
            ],
            Waypoint::Orange => [
                Waypoint::Orange,
                Waypoint::Red,
                Waypoint::Violet,
                Waypoint::Blue,
                Waypoint::Green,
                Waypoint::Yellow,
            ],
            Waypoint::Yellow => [
                Waypoint::Yellow,
                Waypoint::Orange,
                Waypoint::Red,
                Waypoint::Violet,
                Waypoint::Blue,
                Waypoint::Green,
            ],
            Waypoint::Green => [
                Waypoint::Green,
                Waypoint::Yellow,
                Waypoint::Orange,
                Waypoint::Red,
                Waypoint::Violet,
                Waypoint::Blue,
            ],
            Waypoint::Blue => [
                Waypoint::Blue,
                Waypoint::Green,
                Waypoint::Yellow,
                Waypoint::Orange,
                Waypoint::Red,
                Waypoint::Violet,
            ],
            Waypoint::Violet => [
                Waypoint::Violet,
                Waypoint::Blue,
                Waypoint::Green,
                Waypoint::Yellow,
                Waypoint::Orange,
                Waypoint::Red,
            ],
        }
    }

    fn from_char(c: char) -> Self {
        match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Invalid char"),
        }
    }
}

struct Program {
    prog: Vec<Waypoint>,
}

fn parse() -> Program {
    Program {
        prog: include_str!("input.txt")
            .trim()
            .chars()
            .map(Waypoint::from_char)
            .collect(),
    }
}

fn part1(input: &Program) -> u32 {
    let mut curr = 0;
    let mut steps = 0;

    for waypoint in &input.prog {
        if *waypoint == WAYPOINTS[curr] {
            steps += 6;
            continue;
        }

        while *waypoint != WAYPOINTS[curr] {
            curr = (curr + 1) % 6;
            steps += 1;
        }
    }

    steps
}

fn part2(input: &Program) -> usize {
    let mut steps = 0;
    let mut curr = 0;

    let mut freqs: HashMap<Waypoint, usize> = HashMap::new();
    for &w in &input.prog {
        *freqs.entry(w).or_default() += 1;
    }

    while !freqs.is_empty() {
        let waypoint = WAYPOINTS[curr];
        let furthest = waypoint.furthest();

        'inner: for (i, other) in furthest.iter().enumerate() {
            let distance = 6 - i;
            if let Some(freq) = freqs.get_mut(other) {
                *freq -= 1;
                if *freq == 0 {
                    freqs.remove_entry(other);
                }
                steps += distance;
                curr = (curr + distance) % 6;
                break 'inner;
            }
        }
    }

    steps
}

fn main() {
    let input = parse();
    println!("The solution to part 1 is {}.", part1(&input));
    println!("The solution to part 2 is {}.", part2(&input));
}
