use std::collections::{HashMap, HashSet};

pub fn part1() {
    // solution concept: don't try to solve for the position of all the lights, this
    // will be way too hard. instead, calculate the degree of each light (number of
    // other lights it's connected to). on a grid, lights can either have 2 connections
    // (corners), 3 connections (edges), or 4 connections (in the middle); identify the
    // corners. then, navigate the tree to calculate the distance of each light to the
    // corners. whatever light is equidistant to all four corners is the centre.
    let connections = read_connections();
    let light_degrees = {
        let mut light_degrees = HashMap::<u64, u64>::new();
        for &(l1, l2) in connections.iter() {
            *light_degrees.entry(l1).or_insert(0) += 1;
            *light_degrees.entry(l2).or_insert(0) += 1;
        }
        light_degrees
    };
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
    let corners: Vec<_> = light_degrees
        .iter()
        .filter_map(|(&l, &deg)| (deg == 2).then_some(l))
        .collect();

    {
        let mut light_distances = HashMap::<u64, u64>::new();
        let mut wave_distance = 0;
        let mut prev_wave_neighbours = Vec::<u64>::new();
        prev_wave_neighbours.extend(corners);

        let mut this_wave = Vec::<u64>::new();
        while !prev_wave_neighbours.is_empty() {
            assert!(this_wave.is_empty());
            while let Some(light) = prev_wave_neighbours.pop() {
                light_distances.entry(light).or_insert({
                    this_wave.push(light);
                    wave_distance
                });
            }
            prev_wave_neighbours.append(&mut this_wave);
            wave_distance += 1;
        }
    }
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
