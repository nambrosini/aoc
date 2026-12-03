use std::collections::HashSet;

use adventofcode::util::{
    grid::{Grid, Inbound},
    position::Vec2,
};

fn parse(input: &str) -> Grid<char> {
    Grid::parse_from_chars(input)
}

fn part1(input: &str) -> i64 {
    let input = parse(input);

    let mut sum = 0;

    for (x, row) in input.iter().enumerate() {
        for (y, e) in row.iter().enumerate() {
            if e == &'.' {
                continue;
            }

            let max = x.max(y);

            for i in 1..input.len() - max {
                if input[x + i][y + i] == '.' {
                    continue;
                }

                if input[x][y + i] == '#' && input[x + i][y] == '#' {
                    sum += 1;
                }
            }
        }
    }

    sum
}

fn part2(input: &str) -> i64 {
    let input = parse(input);

    let mut sum = 0;

    for (x1, row) in input.iter().enumerate() {
        for (y1, e) in row.iter().enumerate() {
            if e == &'.' {
                continue;
            }

            for x2 in x1..input.len() {
                for y2 in y1 + 1..input.len() {
                    if x2 == x1 && y2 == y1 || input[x2][y2] == '.' {
                        continue;
                    }

                    let dx = (x2 - x1) as i64;
                    let dy = (y2 - y1) as i64;

                    let c = Vec2::new(x2 as i64 - dy, y2 as i64 + dx);
                    let d = Vec2::new(c.x - dx, c.y - dy);

                    if !input.inbound(&c) || !input.inbound(&d) {
                        continue;
                    }

                    if input[c.x()][c.y()] == '#' && input[d.x()][d.y()] == '#' {
                        sum += 1;
                    }
                }
            }
        }
    }

    sum as i64
}

fn main() {
    let input = std::fs::read_to_string("data/input/2026/03.txt").unwrap();

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(part1(input), 2);
    }

    #[test]
    fn test_part1_2() {
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(part1(input), 5);
    }

    #[test]
    fn test_part1_3() {
        let input = "#####
#####
#####
#####
#####";
        assert_eq!(part1(input), 30);
    }

    #[test]
    fn test_part2_1() {
        let input = "....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(part2(input), 1);
    }

    #[test]
    fn test_part2_2() {
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(part2(input), 6);
    }

    #[test]
    fn test_part2_3() {
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part2(input), 5);
    }

    #[test]
    fn test_part2_4() {
        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part2(input), 196);
    }
}
