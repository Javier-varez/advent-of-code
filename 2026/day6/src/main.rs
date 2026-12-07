use std::collections::{BTreeSet, HashMap, HashSet};

fn build_world(lines: &[String]) -> HashMap<usize, HashSet<usize>> {
    let mut map: HashMap<usize, HashSet<usize>> = HashMap::new();

    for line in lines {
        let (source, nodes) = line.split_once("-").unwrap();
        let source: usize = source.parse().unwrap();
        let nodes: Vec<usize> = nodes.split(",").map(|node| node.parse().unwrap()).collect();

        {
            let entry = map.entry(source).or_default();
            entry.extend(&nodes);
        }

        for node in nodes {
            let entry = map.entry(node).or_default();
            entry.insert(source);
        }
    }

    map
}

fn find_corners(world: &HashMap<usize, HashSet<usize>>) -> Vec<usize> {
    world
        .iter()
        .filter(|(_, others)| others.len() == 2)
        .map(|(n, _)| *n)
        .collect()
}

fn distance(a: usize, b: usize, world: &HashMap<usize, HashSet<usize>>) -> usize {
    let mut pending: BTreeSet<(usize, usize)> = BTreeSet::new();
    pending.insert((0, a));

    let mut visited = HashSet::<usize>::new();

    while let Some((count, cur)) = pending.pop_first() {
        if cur == b {
            return count;
        }

        if visited.contains(&cur) {
            continue;
        }
        visited.insert(cur);

        let connected = world.get(&cur).unwrap();
        for node in connected {
            let node = *node;
            pending.insert((count + 1, node));
        }
    }

    unreachable!()
}

fn sorted_corners(world: &HashMap<usize, HashSet<usize>>) -> [usize; 4] {
    let mut corners = find_corners(world);
    let first = corners.swap_remove(0);

    let mut corners: Vec<_> = corners
        .into_iter()
        .map(|c| (c, distance(first, c, world)))
        .collect();
    corners.sort_by_key(|(_, d)| *d);

    let last = corners.last().map(|(c, _)| *c).unwrap();
    let mut corners = corners.into_iter();
    let ((x, _), (y, _)) = (corners.next().unwrap(), corners.next().unwrap());

    [first, x, y, last]
}

fn transpose(map: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let size = map.len();
    let mut result = vec![vec![0; size]; size];

    for x in 0..size {
        for y in 0..size {
            result[y][x] = map[x][y];
        }
    }
    result
}

fn invert_x(map: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let size = map.len();
    let mut result = vec![vec![0; size]; size];

    for x in 0..size {
        for y in 0..size {
            result[x][y] = map[size - 1 - x][y];
        }
    }
    result
}

fn invert_y(map: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let size = map.len();
    let mut result = vec![vec![0; size]; size];

    for x in 0..size {
        for y in 0..size {
            result[x][y] = map[x][size - 1 - y];
        }
    }
    result
}

fn coord_for_id(exp_id: usize, map: &[Vec<usize>]) -> (usize, usize) {
    let (x, y) = map
        .iter()
        .enumerate()
        .find_map(|(x, row)| {
            row.iter()
                .enumerate()
                .find(|(_, id)| **id == exp_id)
                .map(|(y, _)| (x, y))
        })
        .unwrap();
    (x, y)
}

fn part2(world: &HashMap<usize, HashSet<usize>>) -> (usize, usize) {
    let [s, x, y, o] = sorted_corners(world);
    let size = distance(s, x, world);

    let mut coords: HashMap<usize, (usize, usize)> = HashMap::new();
    coords.insert(s, (0, 0));
    coords.insert(x, (size, 0));
    coords.insert(y, (0, size));
    coords.insert(o, (size, size));

    let mut check = vec![vec![None; size + 1]; size + 1];

    for c in world.keys() {
        let d_to_s = distance(s, *c, world);
        let d_to_y = distance(y, *c, world);

        let x = (d_to_s + d_to_y - size) / 2;
        let y = (d_to_s + size - d_to_y) / 2;

        coords.insert(*c, (x, y));

        assert!(check[x][y].is_none());
        check[x][y] = Some(*c);
    }

    let (x1, y1) = coords[&1];
    let (x2, y2) = coords[&2];

    let (x1, y1) = (x1 as isize, y1 as isize);
    let (x2, y2) = (x2 as isize, y2 as isize);

    let (needs_transpose, ix, iy) = if (x1 - x2).abs() == (47 - 29) {
        let invert_x = x2 > x1;
        let invert_y = y2 < y1;
        (false, invert_x, invert_y)
    } else if (y1 - y2).abs() == (47 - 29) {
        let invert_x = y2 > y1;
        let invert_y = x2 < x1;
        (true, invert_x, invert_y)
    } else {
        panic!("WHAT?");
    };

    dbg!((needs_transpose, ix, iy));

    let map = check
        .into_iter()
        .map(|c| c.into_iter().map(|v| v.unwrap()).collect::<Vec<usize>>())
        .collect::<Vec<Vec<usize>>>();

    let map = if needs_transpose { transpose(map) } else { map };
    let map = if ix { invert_x(map) } else { map };
    let map = if iy { invert_y(map) } else { map };

    let (x1, y1) = coord_for_id(1, &map);
    let offset_x = 47 - x1;
    let offset_y = 30 - y1;

    let (x, y) = coord_for_id(2026, &map);
    (x + offset_x, y + offset_y)
}

fn main() {
    let lines: Vec<_> = std::io::stdin().lines().map(|s| s.unwrap()).collect();

    let world = build_world(&lines);
    dbg!(&world);

    let corners = find_corners(&world);
    dbg!(&corners);

    for node in world.keys() {
        let node = *node;
        if corners.contains(&node) {
            continue;
        }

        let distances: Vec<usize> = corners
            .iter()
            .map(|corner| distance(node, *corner, &world))
            .collect();
        let exp = distances.first().unwrap();
        if distances.iter().all(|v| *v == *exp) {
            println!("Center node is {node}");
            break;
        }
    }

    dbg!(part2(&world));
}
