#![allow(dead_code)]

fn main() {
    main_day1_part2();
}

fn main_day1_part1() {
    let numbers: Vec<usize> = std::fs::read_to_string("./data/day1_input.txt")
        .unwrap()
        .lines()
        .map(|s| s.parse().unwrap())
        .collect();

    let mut counts = [0u32; 1000];

    for number in numbers {
        counts[number] += 1;
    }
    let mut maxes = [0, 0, 0];
    let mut argmaxes = [0, 0, 0];
    let mut least_max_idx = 0;
    for (number, &count) in counts.iter().enumerate() {
        if count > maxes[least_max_idx] {
            maxes[least_max_idx] = count;
            argmaxes[least_max_idx] = number;
            least_max_idx = get_least_max_idx(maxes);
        }
    }

    println!("{}", argmaxes[0] * argmaxes[1] * argmaxes[2]);

    fn get_least_max_idx(maxes: [u32; 3]) -> usize {
        let mut least_max = maxes[0];
        let mut least_max_idx = 0;
        for (idx, &max) in maxes.iter().enumerate() {
            if max < least_max {
                least_max = max;
                least_max_idx = idx;
            }
        }
        least_max_idx
    }
    ()
}

fn main_day1_part2() {
    let numbers: Vec<usize> = std::fs::read_to_string("./data/day1_input.txt")
        .unwrap()
        .lines()
        .map(|s| s.parse().unwrap())
        .collect();

    let mut counts = [0u32; 1000];

    for number in numbers {
        counts[number] += 1;
    }
    let mut mins = [u32::MAX, u32::MAX, u32::MAX];
    let mut argmins = [0, 0, 0];
    let mut greatest_min_idx = 0;
    for (number, &count) in counts.iter().enumerate() {
        if count == 0 {
            continue;
        }
        if count < mins[greatest_min_idx] {
            mins[greatest_min_idx] = count;
            argmins[greatest_min_idx] = number;
            greatest_min_idx = get_greatest_min_idx(mins);
        }
    }

    println!("{:?}", argmins[0] * argmins[1] * argmins[2]);

    fn get_greatest_min_idx(mins: [u32; 3]) -> usize {
        let mut greatest_min = 0;
        let mut greateast_min_idx = usize::MAX;
        for (idx, &min) in mins.iter().enumerate() {
            if min >= greatest_min {
                greatest_min = min;
                greateast_min_idx = idx;
            }
        }
        greateast_min_idx
    }
    ()
}
