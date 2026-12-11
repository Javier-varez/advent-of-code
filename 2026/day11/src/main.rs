#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Operation {
    Add(isize),
    Sub(isize),
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum Condition {
    Gt(isize),
    Lt(isize),
}

impl Condition {
    fn validate(&self, acc: isize) -> bool {
        match self {
            Condition::Gt(v) => acc > *v,
            Condition::Lt(v) => acc < *v,
        }
    }

    fn trim_range_to_match(&self, range: Range) -> Range {
        let Range(start, end) = range;
        match self {
            Condition::Gt(v) => Range::from_bounds(start.max(v.saturating_add(1)).min(end), end),
            Condition::Lt(v) => Range::from_bounds(start, end.min(*v).max(start)),
        }
    }

    fn inverse(&self) -> Self {
        match self {
            Condition::Gt(v) => Condition::Lt(v.saturating_add(1)),
            Condition::Lt(v) => Condition::Gt(v.saturating_sub(1)),
        }
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn execute(&self, acc: isize) -> isize {
        if let Some(cond) = self.condition
            && !cond.validate(acc)
        {
            return acc;
        }

        match self.operation {
            Operation::Add(v) => acc + v,
            Operation::Sub(v) => v - acc,
        }
    }

    fn apply_inverse_unconditional(&self, acc: isize) -> isize {
        match self.operation {
            Operation::Add(v) => acc - v,
            Operation::Sub(v) => v - acc,
        }
    }
}

fn parse_instruction(mut line: &str) -> Instruction {
    let mut condition = None;
    if let Some((insn, cond)) = line.split_once(" if acc ") {
        line = insn;
        let (symbol, value) = cond.trim().split_once(" ").unwrap();
        condition = Some(match symbol {
            "<" => Condition::Lt(value.parse().unwrap()),
            ">" => Condition::Gt(value.parse().unwrap()),
            _ => panic!(),
        });
    }

    line = line.trim_start_matches("acc = ");

    let mut operation = None;
    if let Some((_, r)) = line.split_once(" + ") {
        operation.replace(Operation::Add(r.parse().unwrap()));
    } else if let Some((l, _)) = line.split_once(" - ") {
        operation.replace(Operation::Sub(l.parse().unwrap()));
    }

    Instruction {
        operation: operation.unwrap(),
        condition,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Range(isize, isize);

impl Range {
    fn single(v: isize) -> Self {
        Self(v, v + 1)
    }

    fn from_bounds(v1: isize, v2: isize) -> Self {
        Self(v1, v2)
    }

    fn is_empty(&self) -> bool {
        let Range(start, end) = self;
        *start == *end
    }

    fn first(&self) -> isize {
        assert!(self.0 < self.1);
        self.0
    }

    fn last(&self) -> isize {
        assert!(self.0 < self.1);
        self.1 - 1
    }

    fn len(&self) -> usize {
        assert!(self.0 <= self.1);
        (self.1 - self.0) as usize
    }
}

fn unify_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    let mut unified: Vec<Range> = Vec::new();
    ranges.sort_unstable();

    for range in ranges {
        if let Some(last) = unified.last_mut()
            && last.1 >= range.0
        {
            last.1 = last.1.max(range.1);
            continue;
        }
        unified.push(range);
    }
    unified
}

fn part2_fast(insns: &[Instruction]) -> usize {
    let mut ranges = vec![Range::single(2026)];
    for insn in insns.iter().rev() {
        let mut new_ranges = vec![];

        for range in ranges.iter().filter(|r| !r.is_empty()) {
            let mut acc1 = insn.apply_inverse_unconditional(range.first());
            let mut acc2 = insn.apply_inverse_unconditional(range.last());
            if matches!(insn.operation, Operation::Sub(_)) {
                std::mem::swap(&mut acc1, &mut acc2);
            }
            let new_range = Range::from_bounds(acc1, acc2 + 1);

            if let Some(condition) = insn.condition {
                // Range assuming that the operation is applied
                let new_range_with_condition = condition.trim_range_to_match(new_range);
                if !new_range_with_condition.is_empty() {
                    new_ranges.push(new_range_with_condition);
                }

                // Range assuming that the operation is not applied.
                let range_with_false_cond = condition.inverse().trim_range_to_match(*range);
                if !range_with_false_cond.is_empty() {
                    new_ranges.push(range_with_false_cond);
                }
            } else {
                if !new_range.is_empty() {
                    new_ranges.push(new_range);
                }
            }
        }

        ranges = unify_ranges(new_ranges);
    }

    ranges.iter().map(|r| r.len()).sum()
}

fn main() {
    let insns: Vec<Instruction> = std::io::stdin()
        .lines()
        .map(|l| parse_instruction(&l.unwrap()))
        .collect();

    let mut acc = 2026isize;
    for insn in &insns {
        acc = insn.execute(acc);
    }

    println!("{acc}");

    let result = part2_fast(&insns);
    println!("{result}");
}
