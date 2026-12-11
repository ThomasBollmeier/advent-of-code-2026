use regex::Regex;
use std::collections::{HashMap, HashSet};

fn main() {
    part2();
}

fn part1() {
    let pos_map = read_input("input/07/input.txt");
    let mut visited = HashSet::new();
    let mut cache = HashMap::new();
    let (x, y) = eval_position(&pos_map, "SHOVEL", &mut visited, &mut cache).unwrap();
    println!("{},{}", x, y);
}

fn part2() {
    let mut pos_map = read_input("input/07/input.txt");
    let mut absolute_positions = HashMap::new();

    loop {
        let new_absolute_positions = evaluate_positions(&mut pos_map, &mut absolute_positions);
        if !new_absolute_positions {
            break;
        }
    }

    if let Some((x, y)) = absolute_positions.get("SHOVEL") {
        println!("{},{}", x, y);
    } else {
        println!("SHOVEL position could not be determined.");
    }
}

fn evaluate_positions(
    pos_map: &mut HashMap<String, Vec<PositionDescr>>,
    absolute_positions: &mut HashMap<String, (i32, i32)>,
) -> bool {
    let mut new_absolute_positions = false;

    for (id, pos_descrs) in &*pos_map {
        for pos_descr in pos_descrs {
            match pos_descr {
                PositionDescr::Absolute { x, y } => {
                    new_absolute_positions =
                        add_absolute_positions(id, (*x, *y), absolute_positions)
                            || new_absolute_positions;
                }
                PositionDescr::Relative { ref_pos, dx, dy } => {
                    if let Some((ref_x, ref_y)) = absolute_positions.get(ref_pos) {
                        let x = *ref_x + *dx;
                        let y = *ref_y + *dy;
                        new_absolute_positions =
                            add_absolute_positions(id, (x, y), absolute_positions)
                                || new_absolute_positions;
                    } else if let Some((x, y)) = absolute_positions.get(id) {
                        let x = *x - *dx;
                        let y = *y - *dy;
                        new_absolute_positions =
                            add_absolute_positions(ref_pos, (x, y), absolute_positions)
                                || new_absolute_positions;
                    }
                }
                PositionDescr::Between { ref_pos1, ref_pos2 } => {
                    let pos0 = absolute_positions.get(id);
                    let pos1 = absolute_positions.get(ref_pos1);
                    let pos2 = absolute_positions.get(ref_pos2);

                    match (pos0, pos1, pos2) {
                        (Some((x0, y0)), Some((x1, y1)), None) => {
                            let x2 = 2 * x0 - x1;
                            let y2 = 2 * y0 - y1;
                            new_absolute_positions =
                                add_absolute_positions(ref_pos2, (x2, y2), absolute_positions)
                                    || new_absolute_positions;
                        }
                        (Some((x0, y0)), None, Some((x2, y2))) => {
                            let x1 = 2 * x0 - x2;
                            let y1 = 2 * y0 - y2;
                            new_absolute_positions =
                                add_absolute_positions(ref_pos1, (x1, y1), absolute_positions)
                                    || new_absolute_positions;
                        }
                        (None, Some((x1, y1)), Some((x2, y2))) => {
                            let x0 = (x1 + x2) / 2;
                            let y0 = (y1 + y2) / 2;
                            new_absolute_positions =
                                add_absolute_positions(id, (x0, y0), absolute_positions)
                                    || new_absolute_positions;
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }

    new_absolute_positions
}

fn add_absolute_positions(
    id: &str,
    pos: (i32, i32),
    absolute_positions: &mut HashMap<String, (i32, i32)>,
) -> bool {
    if !absolute_positions.contains_key(id) {
        absolute_positions.insert(id.to_string(), pos);
        return true;
    }
    false
}

fn read_input(file_path: &str) -> HashMap<String, Vec<PositionDescr>> {
    let mut ret = HashMap::new();
    let lines = std::fs::read_to_string(file_path).unwrap();

    for line in lines.lines() {
        if let Some((id, pos_descr)) = Parser::new().parse(line) {
            match &pos_descr {
                PositionDescr::Relative {
                    ref_pos,
                    dx: _,
                    dy: _,
                } => {
                    add_position(&mut ret, ref_pos.clone(), pos_descr.clone());
                }
                PositionDescr::Between { ref_pos1, ref_pos2 } => {
                    add_position(&mut ret, ref_pos1.clone(), pos_descr.clone());
                    add_position(&mut ret, ref_pos2.clone(), pos_descr.clone());
                }
                _ => {}
            }
            add_position(&mut ret, id, pos_descr);
        }
    }
    ret
}

fn add_position(
    pos_map: &mut HashMap<String, Vec<PositionDescr>>,
    id: String,
    pos_descr: PositionDescr,
) {
    pos_map.entry(id).or_insert_with(Vec::new).push(pos_descr);
}

fn eval_position(
    pos_map: &HashMap<String, Vec<PositionDescr>>,
    id: &str,
    visited: &mut HashSet<String>,
    cache: &mut HashMap<String, (i32, i32)>,
) -> Option<(i32, i32)> {
    if cache.contains_key(id) {
        return cache.get(id).cloned();
    }

    if visited.contains(id) {
        return None;
    }
    let mut new_visited = visited.clone();
    new_visited.insert(id.to_string());

    let pos_descrs = pos_map.get(id)?;

    for pos_descr in pos_descrs {
        match pos_descr {
            PositionDescr::Absolute { x, y } => {
                cache.insert(id.to_string(), (*x, *y));
                return Some((*x, *y));
            }
            PositionDescr::Relative { ref_pos, dx, dy } => {
                if let Some((ref_x, ref_y)) =
                    eval_position(pos_map, ref_pos, &mut new_visited, cache)
                {
                    let x = ref_x + dx;
                    let y = ref_y + dy;
                    cache.insert(id.to_string(), (x, y));
                    return Some((x, y));
                }
            }
            PositionDescr::Between { ref_pos1, ref_pos2 } => {
                if let (Some((x1, y1)), Some((x2, y2))) = (
                    eval_position(pos_map, ref_pos1, &mut new_visited, cache),
                    eval_position(pos_map, ref_pos2, &mut new_visited, cache),
                ) {
                    let x = (x1 + x2) / 2;
                    let y = (y1 + y2) / 2;
                    cache.insert(id.to_string(), (x, y));
                    return Some((x, y));
                }
            }
        }
    }

    None
}

#[derive(Debug, Clone)]
enum PositionDescr {
    Absolute { x: i32, y: i32 },
    Relative { ref_pos: String, dx: i32, dy: i32 },
    Between { ref_pos1: String, ref_pos2: String },
}

struct Parser {
    re_absolute: Regex,
    re_relative: Regex,
    re_between: Regex,
}

impl Parser {
    fn new() -> Self {
        Parser {
            re_absolute: Regex::new(r#"^([A-Z]+) is at ([+-]?\d+),([+-]?\d+)$"#).unwrap(),
            re_relative: Regex::new(r#"^([A-Z]+) is ([+-]?\d+),([+-]?\d+) from ([A-Z]+)$"#)
                .unwrap(),
            re_between: Regex::new(r"^([A-Z]+) is between ([A-Z]+) and ([A-Z]+)$").unwrap(),
        }
    }

    fn parse(&self, line: &str) -> Option<(String, PositionDescr)> {
        if let Some(captures) = self.re_absolute.captures(line) {
            let id = captures[1].to_string();
            let x = captures[2].parse::<i32>().unwrap();
            let y = captures[3].parse::<i32>().unwrap();
            Some((id, PositionDescr::Absolute { x, y }))
        } else if let Some(captures) = self.re_relative.captures(line) {
            let id = captures[1].to_string();
            let dx = captures[2].parse::<i32>().unwrap();
            let dy = captures[3].parse::<i32>().unwrap();
            let ref_pos = captures[4].to_string();
            Some((id, PositionDescr::Relative { ref_pos, dx, dy }))
        } else if let Some(captures) = self.re_between.captures(line) {
            let id = captures[1].to_string();
            let ref_pos1 = captures[2].to_string();
            let ref_pos2 = captures[3].to_string();
            Some((id, PositionDescr::Between { ref_pos1, ref_pos2 }))
        } else {
            None
        }
    }
}
