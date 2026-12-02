pub fn part1() {
    let waypoints = read_waypoints();
    let mut current_waypoint = 0;
    let mut total_dist = 0;
    for waypoint in waypoints {
        let mut dist = (waypoint - current_waypoint).rem_euclid(6);
        if dist == 0 {
            dist = 6;
        }
        total_dist += dist;
        current_waypoint = waypoint;
    }
    println!("{}", total_dist);
}

fn read_waypoints() -> Vec<i32> {
    let letters = std::fs::read("./data/day2_input.txt").unwrap();
    letters
        .iter()
        .filter(|&&letter| !char::from(letter).is_whitespace())
        .map(|&letter| {
            if letter == b'r' {
                0
            } else if letter == b'o' {
                1
            } else if letter == b'y' {
                2
            } else if letter == b'g' {
                3
            } else if letter == b'b' {
                4
            } else if letter == b'v' {
                5
            } else {
                panic!("invalid letter {} ({})", char::from(letter), letter)
            }
        })
        .collect()
}
