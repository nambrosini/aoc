use std::{
    collections::{HashSet, VecDeque},
    fmt::Display,
    str::FromStr,
};

fn parse(input: &str) -> Vec<Instruction> {
    input
        .trim()
        .split(" ")
        .map(|x| Instruction::from_str(&x[1..x.len() - 1]).unwrap())
        .collect()
}

fn part1(input: &str) -> i64 {
    let instructions = parse(input);

    let mut set = HashSet::new();
    set.insert(0);

    for i in &instructions {
        let vi = i.exec_instruction(0);
        set.insert(vi);
        for ii in &instructions {
            let vii = ii.exec_instruction(vi);
            set.insert(vii);
            for iii in &instructions {
                let viii = iii.exec_instruction(vii);
                set.insert(viii);
            }
        }
    }

    set.iter().sum()
}

fn part2(input: &str) -> i64 {
    let instructions = parse(input);

    let mut set = HashSet::new();

    let mut queue = VecDeque::new();
    queue.push_back(0);

    while let Some(val) = queue.pop_front() {
        for i in &instructions {
            let v = i.exec_instruction(val);
            if set.contains(&v) || v >= 10000 {
                continue;
            }

            set.insert(v);
            queue.push_back(v);
        }
    }

    set.iter().sum()
}

#[derive(Debug)]
enum Instruction {
    Number(i64),
    Mult(i64),
    Div(i64),
    Replace(i64, i64),
    Oct,
    Backspace,
}

impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Instruction::Number(x) => write!(f, "[{x}]"),
            Instruction::Mult(x) => write!(f, "[*{x}]"),
            Instruction::Div(x) => write!(f, "[/{x}]"),
            Instruction::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Instruction::Oct => write!(f, "[oct]"),
            Instruction::Backspace => write!(f, "[bksp]"),
        }
    }
}

impl Instruction {
    fn exec_instruction(&self, val: i64) -> i64 {
        return match self {
            Instruction::Number(x) => val * 10 + x,
            Instruction::Mult(x) => val * x,
            Instruction::Div(x) => val / x,
            Instruction::Replace(a, b) => {
                if val == 0 {
                    return if *a == 0 { *b } else { 0 };
                }
                let mut new_val = 0;
                let digits = (val as f32).log10() as i64 + 1;
                for i in (0..digits).rev() {
                    let x = val / 10i64.pow(i as u32) % 10;
                    if x == *a {
                        new_val = new_val * 10 + *b;
                        continue;
                    }
                    new_val = new_val * 10 + x;
                }

                new_val
            }
            Instruction::Oct => format!("{val:o}").parse().unwrap(),
            Instruction::Backspace => val / 10,
        };
    }
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "oct" {
            return Ok(Self::Oct);
        }
        if s == "bksp" {
            return Ok(Self::Backspace);
        }
        if s.contains("->") {
            let mut split = s.split("->");
            let a = split.next().unwrap().parse().unwrap();
            let b = split.next().unwrap().parse().unwrap();
            return Ok(Self::Replace(a, b));
        }
        if &s.chars().nth(0).unwrap() == &'/' {
            return Ok(Self::Div(s[1..].parse().unwrap()));
        }
        if &s.chars().nth(0).unwrap() == &'*' {
            return Ok(Self::Mult(s[1..].parse().unwrap()));
        }

        Ok(Self::Number(
            s.parse().map_err(|_| String::from("Could not parse"))?,
        ))
    }
}

fn main() {
    let input = std::fs::read_to_string("data/input/2026/05.txt").unwrap();

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oct() {
        let res = Instruction::Oct.exec_instruction(99);

        assert_eq!(res, 143);
    }

    #[test]
    fn test_replace() {
        let res = Instruction::Replace(1, 9).exec_instruction(81);

        assert_eq!(res, 89);
    }

    #[test]
    fn test_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(input), 4268);
    }

    #[test]
    fn test_part2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part2(input), 35332647);
    }
}
