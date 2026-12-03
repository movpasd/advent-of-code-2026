use itertools::Itertools;

pub fn part1() {
    let forest_map = read_forest_map();
    let mut count = 0;
    for (y, xs) in forest_map.tree_coords_by_row() {
        for [&x1, &x2] in xs.iter().array_combinations::<2>() {
            let side_length = x2 - x1;
            if forest_map.get(x1, y + side_length).unwrap_or(false)
                && forest_map.get(x2, y + side_length).unwrap_or(false)
            {
                count += 1
            }
        }
    }
    println!("{}", count);
}

pub fn part2() {
    let forest_map = read_forest_map();
    let tree_coords = forest_map.tree_coords();
    let mut double_count = 0;
    for [&(x1, y1), &(x2, y2)] in tree_coords.iter().array_combinations() {
        let (dx, dy) = (x2 - x1, y2 - y1);
        let (ux, uy) = (-dy, dx); // rotated 90 degrees
        let (x3, y3) = (x1 + ux, y1 + uy);
        let (x4, y4) = (x2 + ux, y2 + uy);

        if forest_map.get(x3, y3).unwrap_or(false) && forest_map.get(x4, y4).unwrap_or(false) {
            double_count += 1;
        }
    }
    let count = double_count / 2;
    println!("{}", count)
}

#[derive(Debug, Clone)]
struct ForestMap {
    trees: Vec<bool>,
    width: i64,
    height: i64,
}
impl ForestMap {
    fn get(&self, x: i64, y: i64) -> Option<bool> {
        if x < 0 || x > self.width || y < 0 || y > self.width {
            None
        } else {
            self.trees.get((y * self.width + x) as usize).copied()
        }
    }
    /// returns vec[(y, vec[x])]
    fn tree_coords_by_row(&self) -> Vec<(i64, Vec<i64>)> {
        (0..self.height)
            .filter_map(|y| {
                let line_coords: Vec<_> = (0..self.width)
                    .filter_map(|x| {
                        if self.get(x, y).unwrap_or(false) {
                            Some(x)
                        } else {
                            None
                        }
                    })
                    .collect();
                if !line_coords.is_empty() {
                    Some((y, line_coords))
                } else {
                    None
                }
            })
            .collect()
    }
    fn tree_coords(&self) -> Vec<(i64, i64)> {
        itertools::iproduct!(0..self.height, 0..self.width)
            .filter_map(|(y, x)| self.get(x, y).unwrap_or(false).then_some((x, y)))
            .collect()
    }
}

fn read_forest_map() -> ForestMap {
    let file = std::fs::read_to_string("./data/day3_input.txt").unwrap();
    let width = file.find('\n').unwrap() as i64; // fine to use byte index because it's ASCII
    let height = file.chars().filter(|&c| c == '\n').count() as i64; // assume newline at eof
    let trees = file
        .chars()
        .filter_map(|c| match c {
            '.' => Some(false),
            '#' => Some(true),
            _ => None,
        })
        .collect();
    ForestMap {
        trees,
        width,
        height,
    }
}
