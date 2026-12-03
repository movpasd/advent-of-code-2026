use itertools::Itertools;

pub fn part1() {
    let forest_map = read_forest_map();
    let mut count = 0;
    for (y, xs) in forest_map.tree_coords_by_line() {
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

#[derive(Debug, Clone)]
struct ForestMap {
    trees: Vec<bool>,
    width: u64,
    height: u64,
}
impl ForestMap {
    fn get(&self, x: u64, y: u64) -> Option<bool> {
        self.trees.get((y * self.width + x) as usize).copied()
    }
    fn tree_coords_by_line(&self) -> Vec<(u64, Vec<u64>)> {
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
}

fn read_forest_map() -> ForestMap {
    let file = std::fs::read_to_string("./data/day3_input.txt").unwrap();
    let width = file.find('\n').unwrap() as u64; // fine to use byte index because it's ASCII
    let height = file.chars().filter(|&c| c == '\n').count() as u64; // assume newline at eof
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
