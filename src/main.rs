use clap::Parser;

const TARGET: u16 = 24;

fn parse_custom(s: &str) -> Result<u16, String> {
    let result = s.trim().parse::<u16>();

    match result {
        Ok(n) => {
            if (1..=13).contains(&n) {
                Ok(n)
            } else {
                Err("Number must be between 1-13".to_string())
            }
        }
        Err(_) => Err(format!("Failed to parse '{}'", s)),
    }
}

#[derive(Parser, Debug)]
#[command(version, about = "The 24 game solver CLI", long_about = None)]
struct Args {
    /// Input 4 digits between 1-13
    #[arg(required = true, value_parser = parse_custom)]
    digit1: u16,
    #[arg(required = true,value_parser = parse_custom)]
    digit2: u16,
    #[arg(required = true,value_parser = parse_custom)]
    digit3: u16,
    #[arg(required = true,value_parser = parse_custom)]
    digit4: u16,
}

#[derive(Debug, Clone)]
struct Pair {
    first: u16,
    second: u16,
}

#[derive(Debug, Clone)]
struct Step {
    pair: Pair,
    operation: String,
    result: u16,
    reverted: bool,
}


impl Pair {
    // A "create method" (Associated Function)
    fn combination(&self) -> Vec<Step> {
        let mut res = Vec::new();
        // A+B
        res.push(Step {
            pair: Pair {
                first: self.first,
                second: self.second,
            },
            operation: "+".to_string(),
            reverted: false,
            result: self.first + self.second,
        });
        // A-B, B-A
        if self.first >= self.second {
            res.push(Step {
                pair: Pair {
                    first: self.first,
                    second: self.second,
                },
                operation: "-".to_string(),
                reverted: false,
                result: self.first - self.second
            });
        }

        if self.second > self.first {
            res.push(Step {
                pair: Pair {
                    first: self.second,
                    second: self.first,
                },
                operation: "-".to_string(),
                reverted: true,
                result: self.second - self.first
            });
        }
        // A*B
        res.push(Step {
            pair: Pair {
                first: self.first,
                second: self.second,
            },
            operation: "*".to_string(),
            reverted: false,
            result: self.second * self.first
        });
        // A/B, B/A
        if self.second != 0 && self.first.is_multiple_of(self.second) {
            res.push(Step {
                pair: Pair {
                    first: self.first,
                    second: self.second,
                },
                operation: "/".to_string(),
                reverted: false,
                result: self.first / self.second
            });
        }

        if self.first != 0 && self.second.is_multiple_of(self.first) {
            res.push(Step {
                pair: Pair {
                    first: self.second,
                    second: self.first,
                },
                operation: "/".to_string(),
                reverted: true,
                result: self.second / self.first
            });
        }

        res
    }
}

fn recursive_solve(v: &Vec<u16>, steps: &mut Vec<Step>) -> Result<String, String> {
    if v.len() == 1 {
        if v[0] == TARGET {
            return Ok("Solution found!!".to_string());
        }
    } else {
        let length = v.len();
        let mut i = 0;
        while i < length - 1 {
            let mut j = i + 1;
            while j < length {
                let current_pair = Pair {
                    first: v[i],
                    second: v[j],
                };

                let mut temp_v: Vec<u16> = Vec::new();

                for n in 0..length {
                    if n == i || n == j {
                        continue;
                    } else {
                        temp_v.push(v[n])
                    }
                }

                let c = current_pair.combination();
                for t in c {
                    let mut new_temp_v = temp_v.clone();
                    new_temp_v.push(t.result);
                    steps.push(t);
                    match recursive_solve(&new_temp_v, steps) {
                        Ok(r) => {
                            return Ok(r)
                        }
                        Err(_) => {
                            steps.pop();
                        }
                    }

                }
                j += 1;
            }
            i += 1;
        }
    }
    Err("No solution".to_string())
}

fn main() {
    let args = Args::parse();
    let four_digits: Vec<u16> = vec![args.digit1, args.digit2, args.digit3, args.digit4];
    let mut steps: Vec<Step> = Vec::with_capacity(3);

    println!("Input = {:?}", four_digits);

    println!("{:?}", recursive_solve(&four_digits, &mut steps));

    if !steps.is_empty() {
        println!("{:?}", steps);
    }
}
