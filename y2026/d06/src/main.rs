use std::collections::{HashMap, HashSet};

type NodeId = u32;

fn add_links(into: &mut Vec<NodeId>, from: &Vec<NodeId>) {
    for id in from {
        add_link(into, *id)
    }
}

fn add_link(into: &mut Vec<NodeId>, id: NodeId) {
    if !into.contains(&id) {
        into.push(id);
    }
}

fn main() {
    let input = std::fs::read_to_string("input.txt").expect("Failed to read file");

    let mut links = HashMap::<NodeId, Vec<NodeId>>::new();

    for line in input.lines() {
        let (id_str, links_str) = line.split_once('-').expect("Failed to find dash in line");

        let lhs_id = id_str.parse::<NodeId>().expect("Failed to parse node ID");
        let link_to: Vec<NodeId> = links_str
            .split(',')
            .map(|s| s.parse::<NodeId>().expect("Failed to parse link ID"))
            .collect();

        add_links(links.entry(lhs_id).or_default(), &link_to);
        for rhs_id in link_to {
            add_link(links.entry(rhs_id).or_default(), lhs_id);
        }
    }

    let corners: Vec<_> = links.iter().filter(|&(_, v)| v.len() == 2).collect();
    let edges: Vec<_> = links.iter().filter(|&(_, v)| v.len() == 3).collect();
    let inners: Vec<_> = links.iter().filter(|&(_, v)| v.len() == 4).collect();

    let num_nodes = links.len();
    let square_side = num_nodes.isqrt();

    let mut grid: Vec<NodeId> = vec![0; num_nodes];

    // find edges
    let mut visited = HashSet::<NodeId>::new();

    let (mut current_id, mut current_v) = corners[0];
    let mut depth = 0;

    visited.insert(*current_id);

    for id in current_v {}
}
