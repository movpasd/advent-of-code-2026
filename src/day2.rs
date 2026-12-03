pub fn part1() {
    let target_waypoints = read_target_waypoints();
    let mut current_waypoint = 0;
    let mut total_dist = 0;
    for target_waypoint in target_waypoints {
        let mut dist = (target_waypoint - current_waypoint).rem_euclid(6);
        if dist == 0 {
            dist = 6;
        }
        total_dist += dist;
        current_waypoint = target_waypoint;
    }
    println!("{}", total_dist);
}

pub fn part2() {
    let target_waypoints = read_target_waypoints();
    let counts = {
        let mut counts = [0; 6];
        counts[0] += 1; // initial waypoint (red)
        for waypoint in target_waypoints {
            counts[waypoint as usize] += 1;
        }
        counts
    };
    // the instructions are grouped into blocks by target; this is because IF there is
    // any identical next target to pick you have to pick it. within each block, each
    // instruction adds 6, these are the "in-block dists". meanwhile, across each block,
    // you pick exactly one extra distance based on the diff between the blocks.
    let in_block_total_dist: i32 = (0..=5).map(|i| ((counts[i] - 1) * 6).max(0)).sum();
    let block_targets = {
        let mut block_targets = [-1i32; 6];
        let mut next_block_idx = 0;
        let mut push_block = |target| {
            block_targets[next_block_idx] = target;
            next_block_idx += 1;
        };
        // we have to go in reverse order except starting at 0, so easier to just do
        // that explicitly
        if counts[0] > 0 {
            push_block(0);
        }
        for target in (1..=5i32).rev() {
            if counts[target as usize] > 0 {
                push_block(target)
            }
        }
        block_targets
    };
    let cross_block_total_dist = {
        let mut acc = 0;
        for (&prev_target, &target) in block_targets.iter().zip(block_targets.iter().skip(1)) {
            if target == -1 {
                break;
            }
            let mut dist = (target - prev_target).rem_euclid(6);
            if dist == 0 {
                dist = 6
            };
            acc += dist;
        }
        acc
    };
    const LETTERS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    for target in block_targets {
        if target == -1 {
            break;
        }
        print!("| {}{} ", counts[target as usize], LETTERS[target as usize])
    }
    println!("|");
    println!(
        "{}, {}, {}",
        in_block_total_dist,
        cross_block_total_dist,
        in_block_total_dist + cross_block_total_dist
    );
}

fn read_target_waypoints() -> Vec<i32> {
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
