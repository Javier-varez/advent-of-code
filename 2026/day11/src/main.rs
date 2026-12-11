#[derive(Debug, Clone, Copy)]
enum Operation {
    Add(isize),
    Sub(isize),
}

#[derive(Debug, Clone, Copy)]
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
}

#[derive(Debug, Clone, Copy)]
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

fn main() {
    let insns: Vec<Instruction> = std::io::stdin()
        .lines()
        .map(|l| parse_instruction(&l.unwrap()))
        .collect();

    let mut acc = 2026isize;
    for insn in insns {
        acc = insn.execute(acc);
    }

    println!("{acc}");
}
