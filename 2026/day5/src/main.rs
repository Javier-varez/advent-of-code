use std::{collections::HashSet, io::Read};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Lit(usize),
    MultLit(usize),
    DivLit(usize),
    Replace { src: usize, dst: usize },
    Octal,
    Backspace,
}

pub fn replace(mut v: usize, src: usize, dst: usize) -> usize {
    if v == 0 && src == 0 {
        return dst;
    }
    let mut c = 0;
    let mut result = 0;
    while v != 0 {
        let digit = v % 10;
        let digit = if digit == src { dst } else { digit };
        result += 10usize.pow(c) * digit;
        c += 1;
        v /= 10;
    }
    result
}

pub fn octal(mut v: usize) -> usize {
    let mut c = 0;
    let mut result = 0;
    while v != 0 {
        let digit = v % 8;
        result += 10usize.pow(c) * digit;
        c += 1;
        v /= 8;
    }
    result
}

impl Button {
    pub fn exec(&self, v: usize) -> usize {
        match self {
            Button::Lit(d) => v * 10 + d,
            Button::MultLit(d) => v * d,
            Button::DivLit(d) => v / d,
            Button::Replace { src, dst } => replace(v, *src, *dst),
            Button::Octal => octal(v),
            Button::Backspace => v / 10,
        }
    }
}

fn parse_input(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|button| {
            match button {
                "[oct]" => return Button::Octal,
                "[bksp]" => return Button::Backspace,
                _ => {}
            };

            let button = button.trim_start_matches("[").trim_end_matches("]");
            if let Some((l, r)) = button.split_once("->") {
                return Button::Replace {
                    src: l.parse().unwrap(),
                    dst: r.parse().unwrap(),
                };
            }

            if button.starts_with("*") {
                return Button::MultLit(button.trim_start_matches("*").parse().unwrap());
            }

            if button.starts_with("/") {
                return Button::DivLit(button.trim_start_matches("/").parse().unwrap());
            }

            Button::Lit(button.parse().unwrap())
        })
        .collect()
}

fn digits(mut v: usize) -> usize {
    let mut c = 0;
    while v != 0 {
        c += 1;
        v /= 10;
    }
    c
}

fn solve(btns: &[Button], max_buttons: Option<usize>) -> usize {
    fn step(
        val: usize,
        btns: &[Button],
        max_buttons: Option<usize>,
        cur_buttons: usize,
        numbers: &mut HashSet<usize>,
    ) {
        if max_buttons.is_some_and(|max_buttons| cur_buttons >= max_buttons) {
            return;
        }

        for btn in btns {
            let val = btn.exec(val);
            if digits(val) > 4 {
                continue;
            }
            if numbers.insert(val) || max_buttons.is_some() {
                step(val, btns, max_buttons, cur_buttons + 1, numbers);
            }
        }
    }

    let mut numbers = HashSet::new();
    step(0, btns, max_buttons, 0, &mut numbers);
    // let mut new_nums: Vec<usize> = numbers.iter().copied().collect();
    // new_nums.sort();
    // dbg!(&new_nums);
    numbers.iter().sum()
}

fn main() {
    let mut input = String::new();
    std::io::stdin().lock().read_to_string(&mut input).unwrap();

    let input = parse_input(&input);
    println!("input: {input:?}");

    let numbers = solve(&input, Some(3));
    println!("part 1: {numbers}");

    let numbers = solve(&input, None);
    println!("part 2: {numbers}");
}

#[cfg(test)]
pub mod tests {
    use super::*;
    #[test]
    fn the_test() {
        assert_eq!(Button::Replace { src: 2, dst: 4 }.exec(5225), 5445);
        assert_eq!(Button::Octal.exec(0x1ff), 777);
        assert_eq!(Button::Octal.exec(0x0f7), 367);
        assert_eq!(Button::DivLit(2).exec(12), 6);
        assert_eq!(Button::MultLit(2).exec(12), 24);
        assert_eq!(Button::Lit(0).exec(2), 20);
        assert_eq!(Button::Lit(4).exec(2), 24);
        assert_eq!(Button::Lit(4).exec(0), 4);
        assert_eq!(Button::Lit(0).exec(0), 0);
        assert_eq!(Button::Backspace.exec(44312), 4431);

        assert_eq!(Button::Replace { src: 0, dst: 4 }.exec(5005), 5445);
    }
}
