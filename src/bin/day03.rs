use std::collections::HashSet;

fn main() {
    println!("#squares = {}", part2("input/03/input.txt"));
}

type Positions = Vec<Vec<i32>>;

fn read_input(file_path: &str) -> Positions {
    let content = std::fs::read_to_string(file_path).expect("Failed to read file");
    content.lines().map(|line| {
        line.chars().enumerate().filter_map(|(col, c)| {
            if c == '#' {
                Some(col as i32)
            } else {
                None
            }
        }).collect()
    }).collect()
}

fn all_corners(positions: &Positions) -> HashSet<(i32, i32)> {
    positions.iter().enumerate().flat_map(|(row, cols)| {
        cols.iter().map(move |&col| (row as i32, col))
    }).collect()
}

fn corner_right_or_below(upper_left: (i32, i32), positions: &Positions) -> HashSet<(i32, i32)> {
    let (row, col) = upper_left;
    positions.iter().enumerate().fold(HashSet::new(), |mut set, (r, cs)| {
        if r as i32 >= row {
            for &c in cs {
                if c > col {
                    set.insert((r as i32, c));
                }
            }
        }
        set
    })
}

fn part2(file: &str) -> usize {
    let mut cnt_squares = 0;
    let positions = read_input(file);
    let all_corners = all_corners(&positions);

    for &upper_left in &all_corners {
        let (y1, x1) = upper_left;
        let corners = corner_right_or_below(upper_left, &positions);
        for other_corner in corners {
            let (y2, x2) = other_corner;
            let dx = x2 - x1;
            let dy = y2 - y1;
            let bottom_left = (y1 + dx, x1 - dy);
            let bottom_right = (y2 + dx, x2 - dy);
            if all_corners.contains(&bottom_left) && all_corners.contains(&bottom_right) {
                cnt_squares += 1;
            }
        }

    }


    cnt_squares
}