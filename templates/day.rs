fn part1(input: &str) -> i64 {
    todo!()
}

fn part2(input: &str) -> i64 {
    todo!()
}

fn main() {
    let input = std::fs::read_to_string("data/input/__YEAR__/__DAY__.txt").unwrap();

    let start = Instant::now();
    let p1 = part1(&input);
    let d = Instant::now().duration_since(start);
    println!("Part 1: {p1} ({}ms)", d.as_millis());

    let start = Instant::now();
    let p2 = part2(&input);
    let d = Instant::now().duration_since(start);
    println!("Part 2: {p2} ({}ms)", d.as_millis());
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
