use std::io::BufRead;

fn handle_pat(p: &str) -> usize {
    let b = p.as_bytes();
    for len in 1.. {
        let valid = (0..len).all(|idx| {
            let iter = b.iter().skip(idx).step_by(len).filter(|v| **v != b'?');

            let mut assignment = None;
            for v in iter {
                match (&assignment, v) {
                    (Some(assigned), v) if assigned != v => {
                        return false;
                    }
                    _ => assignment = Some(*v),
                }
            }
            true
        });

        if valid {
            return len;
        }
    }

    unreachable!()
}

fn main() {
    let lines: Vec<String> = std::io::stdin()
        .lock()
        .lines()
        .map(|l| l.unwrap().trim().to_owned())
        .collect();

    let part1: usize = lines.iter().map(|pat| handle_pat(pat.trim())).sum();
    println!("Part 1 {part1}");

    let part2: usize = handle_pat(&lines.join(""));
    println!("Part 2 {part2}");
}
