use std::cmp::Reverse;
#[allow(unused)]
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

fn main() {
    part1();
}

type Position = (i32, i32);

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug)]
struct Problem {
    width: i32,
    height: i32,
    crystals: HashSet<Position>,
    robots: HashSet<Position>,
    shelters: HashSet<Position>,
}

impl Problem {
    fn new(
        width: i32,
        height: i32,
        crystals: HashSet<Position>,
        robots: HashSet<Position>,
        shelters: HashSet<Position>,
    ) -> Self {
        Problem {
            width,
            height,
            crystals,
            robots,
            shelters,
        }
    }

    // use BFS to find the shortest path from each robot to all reachable shelters,
    // robots can move in 4 directions (up, down, left, right) and cannot move through crystals,
    // other robots, or outside the grid. Return a HashMap of robot positions to their reachable
    // shelters and the distance (number of steps) to each shelter.
    fn find_reachable_shelters(&self) -> HashMap<Position, Vec<(Position, i32)>> {
        self.find_reachable_shelters_for_robots(&self.robots)
    }

    fn find_reachable_shelters_for_robots(&self, robots: &HashSet<Position>) -> HashMap<Position, Vec<(Position, i32)>> {
        let mut reachable_shelters: HashMap<Position, Vec<(Position, i32)>> = HashMap::new();

        for &robot in robots {
            let mut visited: HashSet<Position> = HashSet::new();
            let mut queue: VecDeque<(Position, i32)> = VecDeque::from(vec![(robot, 0)]);
            let mut shelters_found: Vec<(Position, i32)> = Vec::new();

            while let Some((current_pos, distance)) = queue.pop_front() {
                if visited.contains(&current_pos) {
                    continue;
                }
                visited.insert(current_pos);

                if self.shelters.contains(&current_pos) {
                    shelters_found.push((current_pos, distance));
                }

                let neighbors = self.get_neighbors(current_pos);
                for neighbor in neighbors {
                    if !visited.contains(&neighbor)
                        && !self.crystals.contains(&neighbor)
                        && !robots.contains(&neighbor)
                    {
                        queue.push_back((neighbor, distance + 1));
                    }
                }
            }

            reachable_shelters.insert(robot, shelters_found);
        }

        reachable_shelters
    }

    fn get_neighbors(&self, pos: Position) -> Vec<Position> {
        let (x, y) = pos;
        let mut neighbors = Vec::new();

        if x > 0 {
            neighbors.push((x - 1, y));
        }
        if x < self.width - 1 {
            neighbors.push((x + 1, y));
        }
        if y > 0 {
            neighbors.push((x, y - 1));
        }
        if y < self.height - 1 {
            neighbors.push((x, y + 1));
        }

        // neighbors must not be crystals, or other robots:
        neighbors.retain(|neighbor| {
            !self.crystals.contains(neighbor) && !self.robots.contains(neighbor)
        });

        neighbors
    }

    // Use A* search to find the minimum number of simultaneous steps for all robots to reach shelters.
    fn find_min_steps_to_reach_shelters(&self) -> Option<i32> {
        let start = self.robots.clone();
        let mut start_positions: Vec<Position> = start.iter().copied().collect();
        start_positions.sort();

        let mut open_set: BinaryHeap<(Reverse<i32>, Reverse<i32>, Vec<Position>)> =
            BinaryHeap::new();
        let start_h = self.heuristic_distance_to_shelters(&start);
        if start_h == i32::MAX {
            return None;
        }
        open_set.push((Reverse(start_h), Reverse(0), start_positions));

        let mut best_cost_by_state: HashMap<String, i32> = HashMap::new();
        best_cost_by_state.insert(self.robots_to_string(&start), 0);

        while let Some((_, Reverse(steps), current_positions)) = open_set.pop() {
            let current_robots: HashSet<Position> = current_positions.iter().copied().collect();
            let current_state_key = self.robots_to_string(&current_robots);
            if best_cost_by_state
                .get(&current_state_key)
                .is_some_and(|best_cost| steps > *best_cost)
            {
                continue;
            }

            if self.all_robots_reached_shelters(&current_robots) {
                return Some(steps);
            }

            for direction in &[Direction::Up, Direction::Down, Direction::Left, Direction::Right] {
                if let Some(new_positions) = self.move_robots(&current_robots, direction) {
                    let new_steps = steps + 1;
                    let new_state_str = self.robots_to_string(&new_positions);
                    let should_explore = best_cost_by_state
                        .get(&new_state_str)
                        .is_none_or(|best_cost| new_steps < *best_cost);
                    if should_explore {
                        let heuristic = self.heuristic_distance_to_shelters(&new_positions);
                        if heuristic == i32::MAX {
                            continue;
                        }

                        best_cost_by_state.insert(new_state_str, new_steps);
                        let mut new_positions_vec: Vec<Position> =
                            new_positions.iter().copied().collect();
                        new_positions_vec.sort();
                        open_set.push((
                            Reverse(new_steps + heuristic),
                            Reverse(new_steps),
                            new_positions_vec,
                        ));
                    }
                }
            }
        }

        None
    }
    fn heuristic_distance_to_shelters(&self, robots: &HashSet<Position>) -> i32 {
        if robots.is_empty() {
            return 0;
        }

        let reachable_shelters = self.find_reachable_shelters_for_robots(robots);
        let assignments = get_minimal_shelter_assignments(&reachable_shelters);
        if assignments.len() != robots.len() {
            return i32::MAX;
        }

        assignments
            .values()
            .map(|(_, distance)| *distance)
            .max()
            .unwrap_or(0)
    }

    fn robots_to_string(&self, robots: &HashSet<Position>) -> String {
        let mut robot_positions: Vec<Position> = robots
            .iter().cloned().collect();
        robot_positions.sort();
        robot_positions
            .iter()
            .map(|(x, y)| format!("({}, {})", x, y))
            .collect::<Vec<String>>()
            .join(", ")
    }

    fn all_robots_reached_shelters(&self, robots: &HashSet<Position>) -> bool {
        robots.iter().all(|robot| self.shelters.contains(robot))
    }

    fn move_robots(&self, robots: &HashSet<Position>, direction: &Direction) -> Option<HashSet<Position>> {
        let mut new_positions: HashSet<Position> = HashSet::new();

        for &robot in robots {
            let new_pos = self.move_robot(&robot, direction);
            if new_positions.contains(&new_pos) {
                return None; // collision
            }
            new_positions.insert(new_pos);
        }

        Some(new_positions)
    }

    fn move_robot(&self, robot: &Position, direction: &Direction) -> Position {
        let (x, y) = robot;
        let new_pos = match direction {
            Direction::Up => (*x, *y - 1),
            Direction::Down => (*x, *y + 1),
            Direction::Left => (*x - 1, *y),
            Direction::Right => (*x + 1, *y),
        };

        if new_pos.0 < 0 || new_pos.0 >= self.width || new_pos.1 < 0 || new_pos.1 >= self.height {
            return robot.clone(); // out of bounds
        }

        if self.crystals.contains(&new_pos) {
            return robot.clone(); // blocked by crystal
        }

        new_pos
    }
}

fn read_problems_from_file(filename: &str) -> Vec<Problem> {
    let contents = std::fs::read_to_string(filename).expect("Failed to read file");
    let lines = contents.lines();
    let mut problem_lines = Vec::new();
    let mut problems = Vec::new();

    for line in lines {
        if line.trim().is_empty() {
            if !problem_lines.is_empty() {
                let problem = parse_problem(&problem_lines);
                problems.push(problem);
                problem_lines.clear();
            }
            continue;
        }
        problem_lines.push(line);
    }

    if !problem_lines.is_empty() {
        let problem = parse_problem(&problem_lines);
        problems.push(problem);
    }

    problems
}

fn parse_problem(lines: &[&str]) -> Problem {
    let mut width = 0;
    let mut height = 0;
    let mut crystals = HashSet::new();
    let mut robots = HashSet::new();
    let mut shelters = HashSet::new();

    for (y, line) in lines.iter().enumerate() {
        height += 1;
        width = line.len() as i32; // assuming all lines have the same length
        for (x, ch) in line.chars().enumerate() {
            match ch {
                '#' => {
                    crystals.insert((x as i32, y as i32));
                }
                '@' => {
                    robots.insert((x as i32, y as i32));
                }
                'S' => {
                    shelters.insert((x as i32, y as i32));
                }
                '.' => {} // empty space
                _ => panic!("Unexpected character in input: {}", ch),
            }
        }
    }

    Problem::new(width, height, crystals, robots, shelters)
}

// Determine the assignment of robots to shelters that minimizes the total distance traveled by all
// robots. Each robot can only be assigned to one shelter, and each shelter can only be assigned to
// one robot. Return a HashMap of robot positions to their assigned shelter positions and the
// distance to that shelter.
fn get_minimal_shelter_assignments(
    reachable_shelters: &HashMap<Position, Vec<(Position, i32)>>,
) -> HashMap<Position, (Position, i32)> {
    let mut assignments: HashMap<Position, (Position, i32)> = HashMap::new();
    let mut assigned_shelters: HashSet<Position> = HashSet::new();

    for (&robot, shelters) in reachable_shelters {
        let mut min_distance = i32::MAX;
        let mut best_shelter = None;

        for &(shelter, distance) in shelters {
            if !assigned_shelters.contains(&shelter) && distance < min_distance {
                min_distance = distance;
                best_shelter = Some(shelter);
            }
        }

        if let Some(shelter) = best_shelter {
            assignments.insert(robot, (shelter, min_distance));
            assigned_shelters.insert(shelter);
        }
    }

    assignments
}

fn part1() {
    let mut result: u64 = 1;
    let problems = read_problems_from_file("input/10/input.txt");

    for problem in &problems {
        let shelters = problem.find_reachable_shelters();
        let assignments = get_minimal_shelter_assignments(&shelters);
        let distances = assignments.values().map(|(_, distance)| *distance).collect::<Vec<i32>>();
        result *= distances.iter().sum::<i32>() as u64;
    }

    println!("Result: {}", result);
}

fn part2() {
    todo!("Implement part 2 for day 10");
}