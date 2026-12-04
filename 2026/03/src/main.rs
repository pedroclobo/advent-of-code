use std::collections::HashSet;

struct Input {
    trees: HashSet<(i32, i32)>,
}

fn parse() -> Input {
    Input {
        trees: include_str!("input.txt")
            .lines()
            .enumerate()
            .flat_map(|(i, e)| {
                e.chars()
                    .enumerate()
                    .filter(|(_, c)| *c == '#')
                    .map(move |(j, _)| (i as i32, j as i32))
            })
            .collect(),
    }
}

fn part1(input: &Input) -> u64 {
    let mut squares = 0;

    for (x1, y1) in &input.trees {
        for (x2, y2) in &input.trees {
            if (x1, y1) >= (x2, y2) {
                continue;
            }

            if x2 - x1 != y2 - y1 {
                continue;
            }

            let (x3, y3) = (*x2, *y1);
            let (x4, y4) = (*x1, *y2);

            if input.trees.contains(&(x3, y3)) && input.trees.contains(&(x4, y4)) {
                squares += 1;
            }
        }
    }

    squares
}

fn part2(input: &Input) -> u64 {
    let mut squares = 0;

    for (x1, y1) in &input.trees {
        for (x2, y2) in &input.trees {
            if (x1, y1) >= (x2, y2) {
                continue;
            }

            let dx = x2 - x1;
            let dy = y2 - y1;
            if (dx + dy) % 2 != 0 {
                continue;
            }

            let (x3, y3) = ((x1 + x2 - dy) / 2, (y1 + y2 + dx) / 2);
            let (x4, y4) = ((x1 + x2 + dy) / 2, (y1 + y2 - dx) / 2);

            if input.trees.contains(&(x3, y3)) && input.trees.contains(&(x4, y4)) {
                squares += 1;
            }
        }
    }

    squares / 2
}

fn main() {
    let input = parse();
    println!("The solution to part 1 is {}.", part1(&input));
    println!("The solution to part 2 is {}.", part2(&input));
}
