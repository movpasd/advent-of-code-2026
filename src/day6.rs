use std::collections::{HashMap, HashSet, VecDeque};

pub fn part1() {
    // solution concept: don't try to solve for the position of all the lights, this
    // will be way too hard. instead, calculate the degree of each light (number of
    // other lights it's connected to). on a grid, lights can either have 2 connections
    // (corners), 3 connections (edges), or 4 connections (in the middle); identify the
    // corners. then, navigate the tree to calculate the distance of each light to the
    // corners. whatever light is equidistant to all four corners is the centre.

    let connections = read_connections();

    // find corners
    let light_degrees = {
        let mut light_degrees = HashMap::<u64, u64>::new();
        for &(l1, l2) in connections.iter() {
            *light_degrees.entry(l1).or_insert(0) += 1;
            *light_degrees.entry(l2).or_insert(0) += 1;
        }
        light_degrees
    };
    let corners: Vec<_> = light_degrees
        .iter()
        .filter_map(|(&l, &deg)| (deg == 2).then_some(l))
        .collect();
    println!("corners: {corners:?}");

    let light_distances = calc_distances(&connections, &corners);

    println!(
        "centre: {:?}",
        light_distances.iter().max_by_key(|&(_, d)| d).unwrap()
    );
}

pub fn part2() {
    // solution concept: triangulation. calculate distance of 2026 to all three known
    // points, then solve this graphically (outside of code).

    let connections = read_connections();

    const TARGET_LIGHT: u64 = 2026;
    const KNOWN_LIGHTS: [u64; 3] = [1, 2, 3];

    for known_light in KNOWN_LIGHTS {
        // technically I don't need to calculate every single distance, but I already
        // have a function too, so whatever. if I really wanted to I guess I'd add a
        // `stop_search_at: Option<u64>`. could even have done a two-way search.
        let known_distances = calc_distances(&connections, &[known_light]);
        let known_to_target = known_distances.get(&TARGET_LIGHT).unwrap();
        println!("known light #{known_light} <-> target: {known_to_target}");
    }

    // after running this, sadly, this solution doesn't work, because Manhattan distance
    // circles can be degenerate.

    // to improve this solution, we could try finding Manhattan distances between the
    // target and known lights and the corners or the centre, and just pile up the
    // triangulations. we can try!

    const CENTRE_LIGHT: u64 = 40;
    const CORNER_LIGHTS: [u64; 4] = [776, 1347, 563, 772];

    let centre_distances = calc_distances(&connections, &[CENTRE_LIGHT]);
    for known_light in KNOWN_LIGHTS {
        let centre_to_known = centre_distances.get(&known_light).unwrap();
        println!("centre <-> known light #{known_light}: {centre_to_known}");
    }
    let centre_to_target = centre_distances.get(&TARGET_LIGHT).unwrap();
    println!("centre <-> target: {centre_to_target}");

    // still not enough. the points have been chosen so that this doesn't specify the
    // centre.
}

fn calc_distances(connections: &[(u64, u64)], seeds: &[u64]) -> HashMap<u64, u64> {
    let connections_by_light = {
        let mut connections_by_light = HashMap::<u64, HashSet<u64>>::new();
        for &(lhs, rhs) in connections.iter() {
            connections_by_light
                .entry(lhs)
                .or_insert_with(|| HashSet::new())
                .insert(rhs);
            connections_by_light
                .entry(rhs)
                .or_insert_with(|| HashSet::new())
                .insert(lhs);
        }
        connections_by_light
    };

    let mut distances = HashMap::<u64, u64>::new();
    let mut next_lights = VecDeque::<u64>::new();
    for &seed in seeds.iter() {
        next_lights.push_back(seed);
        distances.insert(seed, 0);
    }

    while let Some(light) = next_lights.pop_front() {
        let neighbours = connections_by_light.get(&light).unwrap();
        let &this_distance = distances.get(&light).unwrap();
        for &neighbour in neighbours {
            distances.entry(neighbour).or_insert_with(|| {
                next_lights.push_back(neighbour);
                this_distance + 1
            });
        }
    }
    distances
}

fn read_connections() -> Vec<(u64, u64)> {
    let file = std::fs::read_to_string("./data/day6_input.txt").unwrap();
    let mut connections = Vec::<(u64, u64)>::new();
    for line in file.lines() {
        let (lhs, rhs) = line.split_once("-").unwrap();
        let lhs_light = lhs.parse().unwrap();
        for rhs_item in rhs.split(",") {
            let rhs_light = rhs_item.parse().unwrap();
            connections.push((lhs_light, rhs_light));
        }
    }
    connections
}
