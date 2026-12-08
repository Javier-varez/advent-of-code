use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Location(isize, isize);

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
struct Node(String);

#[derive(Debug, Clone)]
enum NodeDesc {
    Exact(Location),
    Displacement(Node, Location),
    Between(Node, Node),
}

impl Location {
    fn new(x: isize, y: isize) -> Self {
        Self(x, y)
    }

    fn offset(&self, other_loc: Location) -> Self {
        Self(self.0 + other_loc.0, self.1 + other_loc.1)
    }
}

impl Node {
    fn new(node: &str) -> Self {
        Self(node.trim().to_string())
    }
}

fn parse_location(s: &str) -> Location {
    let (x, y) = s.trim().split_once(",").unwrap();
    Location::new(x.parse().unwrap(), y.parse().unwrap())
}

fn parse(lines: &[String]) -> HashMap<Node, NodeDesc> {
    lines
        .iter()
        .map(|l| {
            if let Some((node, location)) = l.split_once("is at") {
                let location = parse_location(location);
                let node = Node::new(node);
                return (node, NodeDesc::Exact(location));
            }

            if let Some((node, other_nodes)) = l.split_once("is between") {
                let node = Node::new(node);
                let (a, b) = other_nodes.split_once("and").unwrap();
                let a = Node::new(a);
                let b = Node::new(b);
                return (node, NodeDesc::Between(a, b));
            }

            let (node, rest) = l.split_once("is").unwrap();
            let (offset, ref_node) = rest.split_once("from").unwrap();
            let node = Node::new(node);
            let offset = parse_location(offset);
            let ref_node = Node::new(ref_node);
            (node, NodeDesc::Displacement(ref_node, offset))
        })
        .collect()
}

fn find_shovel(map: &HashMap<Node, NodeDesc>) -> Location {
    let mut results: HashMap<Node, Location> = HashMap::new();

    fn resolve(
        node: &Node,
        map: &HashMap<Node, NodeDesc>,
        results: &mut HashMap<Node, Location>,
    ) -> Location {
        if let Some(loc) = results.get(node) {
            return *loc;
        }

        let desc = map.get(node).unwrap();
        let loc = match desc {
            NodeDesc::Exact(loc) => *loc,
            NodeDesc::Displacement(node, loc) => {
                let node = resolve(node, map, results);
                node.offset(*loc)
            }
            NodeDesc::Between(a, b) => {
                let Location(xa, ya) = resolve(a, map, results);
                let Location(xb, yb) = resolve(b, map, results);
                Location::new((xa + xb) / 2, (ya + yb) / 2)
            }
        };

        results.insert(node.clone(), loc);
        loc
    }

    resolve(&Node::new("SHOVEL"), map, &mut results)
}

fn main() {
    let lines: Vec<_> = std::io::stdin().lines().map(|l| l.unwrap()).collect();
    let map = parse(&lines);
    let result = find_shovel(&map);
    dbg!(result);
}
