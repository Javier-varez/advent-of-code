use std::collections::HashMap;

use good_lp::{Constraint, Expression, IntoAffineExpression, Solution, SolverModel, variable};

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

    fn with_suffix(&self, suffix: &str) -> Self {
        let mut name = self.0.clone();
        name.push_str(suffix);
        Self(name)
    }
}

fn parse_location(s: &str) -> Location {
    let (x, y) = s.trim().split_once(",").unwrap();
    Location::new(x.parse().unwrap(), y.parse().unwrap())
}

fn parse(lines: &[String]) -> Vec<(Node, NodeDesc)> {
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

fn find_shovel(map: &[(Node, NodeDesc)]) -> Location {
    let map: HashMap<Node, NodeDesc> = map.iter().cloned().collect();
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

    resolve(&Node::new("SHOVEL"), &map, &mut results)
}

struct ProblemVars {
    vars: HashMap<Node, good_lp::VariableDefinition>,
}

impl ProblemVars {
    fn new() -> Self {
        Self {
            vars: HashMap::new(),
        }
    }

    fn add_node(&mut self, node: &Node) {
        self.vars.insert(node.with_suffix("_x"), variable());
        self.vars.insert(node.with_suffix("_y"), variable());
    }

    fn complete(self) -> ProblemDef {
        let mut problem_vars = good_lp::ProblemVariables::new();
        let vars: Vec<good_lp::Variable> =
            problem_vars.add_all(self.vars.values().cloned().collect::<Vec<_>>());

        let vars = self
            .vars
            .into_iter()
            .zip(vars)
            .map(|((node, _), var)| (node, var))
            .collect();

        ProblemDef {
            problem_vars,
            vars,
            constraints: vec![],
        }
    }
}

struct ProblemDef {
    problem_vars: good_lp::ProblemVariables,
    vars: HashMap<Node, good_lp::Variable>,
    constraints: Vec<Constraint>,
}

impl ProblemDef {
    pub fn add_constraint(&mut self, node: Node, desc: NodeDesc) {
        let node_x = node.with_suffix("_x");
        let node_y = node.with_suffix("_y");
        let node_x = self.vars.get(&node_x).unwrap();
        let node_y = self.vars.get(&node_y).unwrap();
        match desc {
            NodeDesc::Exact(location) => {
                let c_x = node_x
                    .into_expression()
                    .eq(Expression::from(location.0 as f64));
                let c_y = node_y
                    .into_expression()
                    .eq(Expression::from(location.1 as f64));
                self.constraints.push(c_x);
                self.constraints.push(c_y);
            }
            NodeDesc::Displacement(a, offset) => {
                let a_x = a.with_suffix("_x");
                let a_y = a.with_suffix("_y");
                let a_x = self.vars.get(&a_x).unwrap();
                let a_y = self.vars.get(&a_y).unwrap();

                let c_x = node_x.into_expression().eq(*a_x + offset.0 as f64);
                let c_y = node_y.into_expression().eq(*a_y + offset.1 as f64);
                self.constraints.push(c_x);
                self.constraints.push(c_y);
            }
            NodeDesc::Between(a, b) => {
                let a_x = a.with_suffix("_x");
                let a_y = a.with_suffix("_y");
                let a_x = self.vars.get(&a_x).unwrap();
                let a_y = self.vars.get(&a_y).unwrap();

                let b_x = b.with_suffix("_x");
                let b_y = b.with_suffix("_y");
                let b_x = self.vars.get(&b_x).unwrap();
                let b_y = self.vars.get(&b_y).unwrap();

                let c_x = node_x.into_expression().eq((*b_x + *a_x) / 2.0);
                let c_y = node_y.into_expression().eq((*b_y + *a_y) / 2.0);
                self.constraints.push(c_x);
                self.constraints.push(c_y);
            }
        }
    }

    pub fn solve(self) {
        let x_x = *self.vars.get(&Node("X_x".to_string())).unwrap();
        let x_y = *self.vars.get(&Node("X_y".to_string())).unwrap();
        let model = self
            .problem_vars
            .minimise(x_x + x_y)
            .using(good_lp::default_solver);

        let model = model.with_all(self.constraints);
        let result = model.solve().unwrap();
        let x_x = result.value(x_x);
        let x_y = result.value(x_y);
        dbg!((x_x, x_y));
    }
}

fn main() {
    let lines: Vec<_> = std::io::stdin().lines().map(|l| l.unwrap()).collect();
    let map = parse(&lines);
    let result = find_shovel(&map);
    dbg!(result);

    let mut problem = ProblemVars::new();
    for (node, desc) in &map {
        problem.add_node(node);
        match desc {
            NodeDesc::Between(a, b) => {
                problem.add_node(a);
                problem.add_node(b);
            }
            NodeDesc::Displacement(a, _) => {
                problem.add_node(a);
            }
            _ => {}
        }
    }

    let mut problem = problem.complete();
    for (node, desc) in map {
        problem.add_constraint(node, desc);
    }

    problem.solve();
}
