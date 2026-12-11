use std::collections::HashSet;
use regex::Regex;

fn main() {
    part1();
}

#[derive(Clone, Debug)]
enum Action {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Replace { old: i32, new: i32 },
    ToOctal,
    Backspace,
}

fn parse_actions(file_name: &str) -> Vec<Action> {
    let content = std::fs::read_to_string(file_name).expect("Failed to read file");
    let mut action_strs = Vec::new();
    let mut action_str = String::new();
    let mut inside_brackets = false;
    let mut ret = Vec::new();

    for ch in content.chars() {
        if inside_brackets {
            if ch == ']' {
                action_strs.push(action_str.clone());
                action_str.clear();
                inside_brackets = false;
            } else {
                action_str.push(ch);
            }
        } else if ch == '[' {
            inside_brackets = true;
        }

    }

    for action_str in action_strs {
        if action_str == "oct" {
            ret.push(Action::ToOctal);
        } else if action_str == "bksp" {
            ret.push(Action::Backspace);
        } else if let Some(captures) = Regex::new(r"^(\d+)$").unwrap().captures(&action_str) {
            let digit = captures[1].parse::<i32>().unwrap();
            ret.push(Action::Append(digit));
        } else if let Some(captures) = Regex::new(r"^\*(\d+)$").unwrap().captures(&action_str) {
            let factor = captures[1].parse::<i32>().unwrap();
            ret.push(Action::Multiply(factor));
        } else if let Some(captures) = Regex::new(r"^/(\d+)$").unwrap().captures(&action_str) {
            let divisor = captures[1].parse::<i32>().unwrap();
            ret.push(Action::Divide(divisor));
        } else if let Some(captures) = Regex::new(r"^(\d+)->(\d+)$").unwrap().captures(&action_str) {
            let old = captures[1].parse::<i32>().unwrap();
            let new = captures[2].parse::<i32>().unwrap();
            ret.push(Action::Replace { old, new });
        }
    }

    ret
}

fn apply_action(value: i32, action: &Action) -> i32 {
    match action {
        Action::Append(digit) => value * 10 + digit,
        Action::Multiply(factor) => value * factor,
        Action::Divide(divisor) => value / divisor,
        Action::Replace { old, new } => {
            let mut result = 0;
            let mut multiplier = 1;
            let mut temp_value = value;

            while temp_value > 0 {
                let digit = temp_value % 10;
                if digit == *old {
                    result += new * multiplier;
                } else {
                    result += digit * multiplier;
                }
                temp_value /= 10;
                multiplier *= 10;
            }

            result
        }
        Action::ToOctal => {
            let mut octal_value = 0;
            let mut multiplier = 1;
            let mut temp_value = value;

            while temp_value > 0 {
                octal_value += (temp_value % 8) * multiplier;
                temp_value /= 8;
                multiplier *= 10;
            }

            octal_value
        }
        Action::Backspace => value / 10,
    }
}

fn apply_actions(initial_value: i32, actions: &[Action]) -> i32 {
    actions.iter().fold(initial_value, |value, action| apply_action(value, action))
}

fn get_all_action_sequences(all_actions: &[Action], n: usize) -> Vec<Vec<Action>> {
    if n == 0 {
        return vec![vec![]];
    }

    let mut sequences = Vec::new();
    for action in all_actions {
        let sub_sequences = get_all_action_sequences(all_actions, n - 1);
        for mut sub_sequence in sub_sequences {
            sub_sequence.insert(0, action.clone());
            sequences.push(sub_sequence);
        }
    }

    sequences
}

fn part1() {
    use Action::*;

    let all_actions = parse_actions("input/05/input.txt");
    let mut all_sequences: Vec<Vec<Action>> = Vec::new();
    for n in 1..=3 {
        let sequences = get_all_action_sequences(&all_actions, n);
        all_sequences.extend(sequences);
    }

    let values: HashSet<i32> = all_sequences.iter()
        .map(|seq| apply_actions(0, seq))
        .collect();

    let result: i32 = values.iter().sum();

    println!("{result}");
}


