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
    let degrees = calc_degrees(&connections);
    let corners: Vec<_> = degrees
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
    // approach: walk through the entire grid, finding the co-ordinate of every node
    // relative to a basis, and then transforming those relative co-ordinates to place
    // the known lights where they need to end up.

    // to define the co-ordiante system, we pick a corner as the origin, specify it as
    // (0, 0), and pick one of the nodes next to it as the "basis point", specified as
    // (0, 1). the node connected to (0, 1) with degree 2 is (0, 2); the node connected
    // to (0, 3) with degree 3 is (0, 3); and so on. this assigns relative co-ordinates
    // to the whole "basis edge", the edge that the basis point belongs to.

    // once we have these, we can get the co-ordinates of every point by calculating its
    // distance R to the corner and R' to (0, R). because it's at a distance R from the
    // corner, it must be of the form (x, R-x) for some x; we can convince ourselves
    // geometrically that x = 2R'.

    let connections = read_connections();
    let connections_by_light = calc_connections_by_light(&connections);
    let degrees = calc_degrees(&connections);

    const CORNER_LIGHTS: [u64; 4] = [776, 1347, 563, 772];
    const ORIGIN: u64 = CORNER_LIGHTS[0];
    println!("origin: {ORIGIN} -> (0, 0)");

    // pick out a basis point
    let &basis_point = connections_by_light
        .get(&ORIGIN)
        .unwrap()
        .iter()
        .next()
        .unwrap();
    println!("basis point: {basis_point:?} -> (0, 1)");

    // walk x-axis edge
    let basis_edge = {
        let mut basis_edge = vec![ORIGIN, basis_point];
        let mut previous_point = ORIGIN;
        loop {
            let &current_point = basis_edge.last().unwrap();
            let Some(next_point) =
                connections_by_light
                    .get(&current_point)
                    .and_then(|current_neighbours| {
                        let next_point_candidates = current_neighbours
                            .iter()
                            .copied()
                            .filter(|&neighbour| *degrees.get(&neighbour).unwrap() == 3)
                            .filter(|&neighbour| neighbour != previous_point)
                            .collect::<Vec<_>>();
                        assert!(next_point_candidates.len() <= 1);
                        next_point_candidates.get(0).copied()
                    })
            else {
                break;
            };
            basis_edge.push(next_point);
            previous_point = current_point;
        }
        basis_edge
    };
    println!("basis edge: {basis_edge:?}");

    const TARGET_LIGHT: u64 = 2026;
    const KNOWN_LIGHTS: [u64; 3] = [1, 2, 3];
}

fn calc_degrees(connections: &[(u64, u64)]) -> HashMap<u64, u64> {
    let mut degrees = HashMap::<u64, u64>::new();
    for &(l1, l2) in connections.iter() {
        *degrees.entry(l1).or_insert(0) += 1;
        *degrees.entry(l2).or_insert(0) += 1;
    }
    degrees
}

fn calc_connections_by_light(connections: &[(u64, u64)]) -> HashMap<u64, HashSet<u64>> {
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
}

fn calc_distances(connections: &[(u64, u64)], seeds: &[u64]) -> HashMap<u64, u64> {
    let connections_by_light = calc_connections_by_light(connections);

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

// ---

fn part2_first_attempt() {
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
    // centre. gonna have to try something different.
}
