use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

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

    let light_distances = {
        let mut light_distances = HashMap::<u64, u64>::new();
        let mut next_lights = VecDeque::<u64>::new();
        for &corner in corners.iter() {
            next_lights.push_back(corner);
            light_distances.insert(corner, 0);
        }

        while let Some(light) = next_lights.pop_front() {
            let neighbours = connections_by_light.get(&light).unwrap();
            let &this_distance = light_distances.get(&light).unwrap();
            for &neighbour in neighbours {
                light_distances.entry(neighbour).or_insert_with(|| {
                    next_lights.push_back(neighbour);
                    this_distance + 1
                });
            }
        }
        light_distances
    };
    println!("{:?}", light_distances.iter().max_by_key(|&(l, d)| d));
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
