use std::boxed::BoxedArrayIntoIter;
use std::collections::HashSet;

fn main() {
    part2();
}

#[derive(Debug)]
struct Instruction {
    operation: Operation,
    constraint: Option<Constraint>,
}

impl Instruction {
    fn find_inputs_for_output(&self, output: i64) -> Vec<i64> {
        let mut inputs = Vec::new();
        let reverted_operation = self.operation.revert();
        let input = reverted_operation.apply(output);

        if let Some(constraint) = &self.constraint {
            if constraint.is_satisfied(input) {
                inputs.push(input);
            }
            if !constraint.is_satisfied(output) { // output == input if doesn't satisfy the constraint
                inputs.push(output);
            }
        } else {
            inputs.push(input);
        }

        inputs
    }

    fn find_input_intervals_for_output_interval(&self, output: &Interval) -> Vec<Interval> {
        let mut inputs = Vec::new();
        let reverted_operation = self.operation.revert();
        let input = output.apply_operation(&reverted_operation);

        if let Some(constraint) = &self.constraint {
            let input_interval = input.apply_constraint(constraint);
            if let Some(interval) = input_interval {
                inputs.push(interval);
            }
            let output_interval = output.apply_constraint(&constraint.negate());
            if let Some(interval) = output_interval { // output == input if doesn't satisfy the constraint
                inputs.push(interval);
            }
        } else {
            inputs.push(input);
        }

        inputs
    }
}

#[derive(Debug, Clone)]
enum Operation {
    Add(i64),
    Subtract(i64),
}

impl Operation {
    fn apply(&self, i: i64) -> i64 {
        match self {
            Operation::Add(value) => i + value,
            Operation::Subtract(value) => value - i,
        }
    }

    fn revert(&self) -> Operation {
        match self {
            Operation::Add(value) => Operation::Add(-*value),
            Operation::Subtract(value) => self.clone(),
        }
    }
}

#[derive(Debug)]
enum Constraint {
    LessThan(i64),
    GreaterThan(i64),
}

impl Constraint {
    fn is_satisfied(&self, value: i64) -> bool {
        match self {
            Constraint::LessThan(limit) => value < *limit,
            Constraint::GreaterThan(limit) => value > *limit,
        }
    }

    fn negate(&self) -> Constraint {
        match self {
            Constraint::LessThan(limit) => Constraint::GreaterThan(*limit-1),
            Constraint::GreaterThan(limit) => Constraint::LessThan(*limit+1),
        }
    }
}

#[derive(Debug, Clone, Ord, PartialEq, Eq, PartialOrd)]
struct  Interval(i64, i64); // [start, end] both inclusive

impl Interval {

    fn size(&self) -> i64 {
        self.1 - self.0 + 1
    }

    fn apply_constraint(&self, constraint: &Constraint) -> Option<Interval> {
        match constraint {
            Constraint::LessThan(limit) => {
                if self.0 >= *limit {
                    None
                } else {
                    Some(Interval(self.0, std::cmp::min(self.1, *limit - 1)))
                }
            }
            Constraint::GreaterThan(limit) => {
                if self.1 <= *limit {
                    None
                } else {
                    Some(Interval(std::cmp::max(self.0, *limit + 1), self.1))
                }
            }
        }
    }

    fn apply_operation(&self, operation: &Operation) -> Interval {
        let start = operation.apply(self.0);
        let end = operation.apply(self.1);
        Interval(std::cmp::min(start, end), std::cmp::max(start, end))
    }

    fn merge(&self, other: &Interval) -> Option<Interval> {
        if self.1 < other.0 - 1 || other.1 < self.0 - 1 {
            None
        } else {
            Some(Interval(std::cmp::min(self.0, other.0), std::cmp::max(self.1, other.1)))
        }
    }

    fn merge_all(intervals: &Vec<Interval>) -> Vec<Interval> {
        let mut ret = Vec::new();
        let mut to_be_merged: Vec<Interval> = intervals
            .iter()
            .cloned()
            .collect();
        to_be_merged.sort_by(|a, b| a.cmp(&b));

        let mut current = None;
        for intv in to_be_merged {
            match current {
                None => {
                    current = Some(intv.clone());
                }
                Some(ref mut curr) => {
                    if let Some(merged) = curr.merge(&intv) {
                        *curr = merged;
                    } else {
                        ret.push(curr.clone());
                        current = Some(intv.clone());
                    }
                }
            }
        }

        if let Some(curr) = current {
            ret.push(curr);
        }

        ret
    }
}

fn read_input(file_path: &str) -> Vec<Instruction> {
    let input = std::fs::read_to_string(file_path).expect("Failed to read input file");
    input.lines().map(|line| parse_line(line)).collect()
}

fn parse_line(line: &str) -> Instruction {
    // line ::= 'acc' '=' 'acc' '+' <number> constraint? | 'acc' '=' <number> '-' 'acc' constraint?
    let parts: Vec<&str> = line.split_whitespace().collect();
    let operation = if parts[3] == "+" {
        Operation::Add(parts[4].parse().unwrap())
    } else {
        Operation::Subtract(parts[2].parse().unwrap())
    };
    let constraint = if parts.len() > 5 {
        Some(match parts[7] {
            "<" => Constraint::LessThan(parts[8].parse().unwrap()),
            ">" => Constraint::GreaterThan(parts[8].parse().unwrap()),
            _ => panic!("Invalid constraint"),
        })
    } else {
        None
    };
    Instruction {
        operation,
        constraint,
    }
}

fn eval_instruction(instruction: &Instruction, acc: i64) -> i64 {
    if let Some(constraint) = &instruction.constraint {
        match constraint {
            Constraint::LessThan(limit) => {
                if acc >= *limit {
                    return acc;
                }
            }
            Constraint::GreaterThan(limit) => {
                if acc <= *limit {
                    return acc;
                }
            }
        }
    }
    instruction.operation.apply(acc)
}

fn eval(instructions: &[Instruction], initial_acc: i64) -> i64 {
    let mut acc = initial_acc;
    for instruction in instructions {
        acc = eval_instruction(instruction, acc);
    }
    acc
}

fn part1() {
    let instructions = read_input("input/11/input.txt");
    let result = eval(&instructions, 2026);
    println!("Result: {}", result);
}

fn part2() {
    let instructions = read_input("input/11/input.txt");
    let instructions = instructions
        .iter()
        .rev()
        .collect::<Vec<&Instruction>>();

    let mut targets = vec![Interval(2026, 2026)];
    let n = instructions.len();
    for (i, inst) in instructions.iter().enumerate() {
        let mut new_targets = Vec::new();
        for target in &targets {
            let inputs = inst.find_input_intervals_for_output_interval(target);
            new_targets.extend(inputs);
        }
        targets = Interval::merge_all(&new_targets);
        println!("#New target intervals after instruction {} / {}: {:?}", i + 1, n, targets.len());
    }

    let total_size: i64 = targets.iter().map(|interval| interval.size()).sum();
    println!("Total number of possible inputs: {}", total_size);

}
