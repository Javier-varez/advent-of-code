#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PasswdParams {
    seed: String,
    start: usize,
    len: usize,
}

fn parse(lines: &[String]) -> PasswdParams {
    let seed = lines[0].trim_start_matches("Seed: ").parse().unwrap();
    let start = lines[1]
        .trim_start_matches("Password start: ")
        .parse()
        .unwrap();
    let len = lines[2]
        .trim_start_matches("Password length: ")
        .parse()
        .unwrap();
    PasswdParams { seed, start, len }
}

impl PasswdParams {
    fn generate(&self) -> String {
        let mut result = self.seed.clone();

        for n in 1.. {
            if result.chars().count() >= self.start + self.len {
                return result.chars().skip(self.start - 1).take(self.len).collect();
            }

            let offset = n - 1;
            let count = n;
            let extension: String = result.chars().skip(offset).take(count).collect();
            let extension: String = extension.chars().rev().collect();
            result.push_str(&extension);
        }

        result
    }
}

fn main() {
    let input: Vec<String> = std::io::stdin().lines().map(|l| l.unwrap()).collect();
    let params = parse(&input);
    println!("params {params:?}");
    let passwd = params.generate();
    println!("passwd {passwd:?}");
}
