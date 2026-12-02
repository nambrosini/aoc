use std::collections::HashMap;

fn get_waypoints() -> HashMap<char, usize> {
    [('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]
        .into_iter()
        .collect()
}

fn part1(input: &str) -> i64 {
    let waypoints = get_waypoints();
    let waypoints_len = waypoints.len();
    let mut input = input.trim().chars();
    let mut current = input.next().unwrap();
    let mut sum = if waypoints[&current] == 0 {
        waypoints_len
    } else {
        waypoints[&current]
    };
    while let Some(next) = input.next() {
        let current_pos = waypoints[&current];
        let next_pos = waypoints[&next];

        if current_pos < next_pos {
            sum += next_pos - current_pos;
        } else if current_pos > next_pos {
            sum += waypoints_len - current_pos + next_pos;
        } else {
            sum += waypoints_len;
        }

        current = next;
    }

    sum as i64
}

fn part2(input: &str) -> i64 {
    let waypoints = get_waypoints();
    let waypoints_len = waypoints.len();
    let mut input: Vec<char> = input.trim().chars().collect();

    let mut current = 'r';
    let mut sum = 0;

    while !input.is_empty() {
        if input.contains(&current) {
            sum += waypoints_len;
            input.remove(input.iter().position(|x| x == &current).unwrap());
            continue;
        }

        let mut count = 0;

        while !input.contains(&current) {
            count += 1;
            let cur_pos = waypoints[&current];
            let prev = if cur_pos == 0 {
                waypoints_len - 1
            } else {
                cur_pos - 1
            };
            current = *waypoints.iter().find(|(_, v)| v == &&prev).unwrap().0;
        }

        sum += waypoints_len - count;
        input.remove(input.iter().position(|x| x == &current).unwrap());
    }

    sum as i64
}

fn main() {
    let input = std::fs::read_to_string("data/input/2026/02.txt").unwrap();

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = "roygbv";
        assert_eq!(part1(input), 11);
    }

    #[test]
    fn test_part1_2() {
        let input = "vbgyor";
        assert_eq!(part1(input), 30);
    }

    #[test]
    fn test_part1_3() {
        let input = "vvvvvv";
        assert_eq!(part1(input), 35);
    }

    #[test]
    fn test_part2_1() {
        let input = "vrvbvg";
        assert_eq!(part2(input), 33);
    }

    #[test]
    fn test_part2_2() {
        let input = "groovyyoyo";
        assert_eq!(part2(input), 55);
    }

    #[test]
    fn test_part2_3() {
        let input = "roygbvroygbvroygbv";
        assert_eq!(part2(input), 103);
    }
}
