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
    let result: usize = std::io::stdin()
        .lock()
        .lines()
        .map(|pat| {
            let pat = pat.unwrap();
            handle_pat(pat.trim())
        })
        .sum();
    println!("Part 1 {result}");
}
