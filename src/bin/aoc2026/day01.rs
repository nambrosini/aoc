use std::{cmp::Ordering, collections::HashMap};

fn parse(input: &str) -> Vec<i64> {
    input
        .trim()
        .lines()
        .map(|x| x.parse::<i64>().unwrap())
        .collect()
}

fn part1(input: &str) -> i64 {
    let input = parse(input);
    let mut map: HashMap<i64, usize> = HashMap::new();

    input.iter().for_each(|&x| {
        let entry = map.entry(x).or_default();
        *entry += 1;
    });

    get_top_3(&map, Ordering::Greater)
}

fn part2(input: &str) -> i64 {
    let input = parse(input);
    let mut map: HashMap<i64, usize> = HashMap::new();

    input.iter().for_each(|&x| {
        let entry = map.entry(x).or_default();
        *entry += 1;
    });

    get_top_3(&map, Ordering::Less)
}

fn get_top_3(map: &HashMap<i64, usize>, ord: Ordering) -> i64 {
    let mut top: [(i64, usize); 3] = [(0, if ord == Ordering::Less { usize::MAX } else { 0 }); 3];
    for (&n, &c) in map.iter() {
        if c.cmp(&top[2].1) == ord {
            top[2] = (n, c);
            if top[2].1.cmp(&top[1].1) == ord {
                top.swap(1, 2)
            }
            if top[1].1.cmp(&top[0].1) == ord {
                top.swap(0, 1)
            }
        }
    }

    top.iter().fold(1, |acc, x| acc * x.0)
}

fn main() {
    let input = std::fs::read_to_string("data/input/2026/01.txt").unwrap();

    let start = std::time::Instant::now();
    let result = part1(&input);
    println!("Part 1: {} ({:?})", result, start.elapsed());

    let start = std::time::Instant::now();
    let result = part2(&input);
    println!("Part 2: {} ({:?})", result, start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "";
        assert_eq!(part1(input), 0);
    }

    #[test]
    fn test_part2() {
        let input = "";
        assert_eq!(part2(input), 0);
    }
}
