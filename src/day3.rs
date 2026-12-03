pub fn part1() {
    let forest_map = read_forest_map();
}

#[derive(Debug, Clone)]
struct ForestMap {
    trees: Vec<bool>,
    width: u64,
    height: u64,
}
impl ForestMap {
    fn get(&self, x: u64, y: u64) -> bool {
        self.trees[(y * self.width + x) as usize]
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
