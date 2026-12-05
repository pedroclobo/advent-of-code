use std::str::FromStr;

struct Input {
    barcodes: Vec<Barcode>,
}

struct Barcode {
    codes: Vec<Option<Color>>,
}

impl FromStr for Barcode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Barcode {
            codes: s
                .chars()
                .map(|c| match c {
                    '?' => None,
                    _ => Some(Color::from_char(c)),
                })
                .collect(),
        })
    }
}

impl Barcode {
    fn fits(&self, k: usize) -> bool {
        let mut slots: Vec<Option<Color>> = vec![None; k];

        for (i, code) in self.codes.iter().enumerate() {
            if let Some(c) = code {
                match slots[i % k] {
                    None => slots[i % k] = Some(*c),
                    Some(s) if s != *c => return false,
                    _ => {}
                }
            }
        }

        true
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Invalid char"),
        }
    }
}

fn parse() -> Input {
    Input {
        barcodes: include_str!("input.txt")
            .lines()
            .map(|line| Barcode::from_str(line.trim()).expect("Invalid input"))
            .collect(),
    }
}

fn part1(input: &Input) -> usize {
    let mut instructions = 0;

    for barcode in &input.barcodes {
        for k in 1..=barcode.codes.len() {
            if barcode.fits(k) {
                instructions += k;
                break;
            }
        }
    }

    instructions
}

fn part2(input: &Input) -> usize {
    let barcode = Barcode {
        codes: input
            .barcodes
            .iter()
            .flat_map(|b| b.codes.iter().copied())
            .collect(),
    };

    for k in 1..=barcode.codes.len() {
        if barcode.fits(k) {
            return k;
        }
    }

    unreachable!()
}

fn main() {
    let input = parse();
    println!("The solution to part 1 is {}.", part1(&input));
    println!("The solution to part 2 is {}.", part2(&input));
}
