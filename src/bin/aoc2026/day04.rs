use itertools::Itertools;

fn part1(input: &str) -> i64 {
    let barcodes: Vec<&str> = input.lines().collect();

    let mut res = 0;

    for barcode in barcodes {
        let barcode: Vec<char> = barcode.chars().collect();
        let mut res_res = 0;
        'outer: for i in 1..barcode.len() {
            let mut instructions = vec!['?'; i];
            let chunks = barcode.iter().chunks(i);
            for chunk in &chunks {
                for (i, c) in chunk.enumerate() {
                    if c == &'?' {
                        continue;
                    }
                    if instructions[i] == '?' {
                        instructions[i] = *c;
                        continue;
                    }
                    if instructions[i] != *c {
                        continue 'outer;
                    }
                }
            }
            res_res = instructions.len();
            break;
        }
        if res_res == 0 {
            res_res = barcode.len();
        }
        res += res_res;
    }

    res as i64
}

fn part2(input: &str) -> i64 {
    let barcode: Vec<char> = input.replace("\n", "").chars().collect();
    'outer: for i in 1..barcode.len() {
        let mut instructions = vec!['?'; i];
        let chunks = barcode.iter().chunks(i);
        for chunk in &chunks {
            for (i, c) in chunk.enumerate() {
                if c == &'?' {
                    continue;
                }
                if instructions[i] == '?' {
                    instructions[i] = *c;
                    continue;
                }
                if instructions[i] != *c {
                    continue 'outer;
                }
            }
        }
        return instructions.len() as i64;
    }

    unreachable!()
}

fn main() {
    let input = std::fs::read_to_string("data/input/2026/04.txt").unwrap();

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
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(part1(input), 16);
    }

    #[test]
    fn test_part1_2() {
        let input = "?rr
???ro?o
???rr?
??b?bb
b?o?y??y
roygbv";

        assert_eq!(part1(input), 14);
    }

    #[test]
    fn test_part2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(part2(input), 16);
    }
}
