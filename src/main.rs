use clap::Parser;

const TARGET: u16 = 24;

#[derive(Debug, Clone)]
struct NodeDigit {
    expr: String,
    value: u16,
}

fn parse_custom(s: &str) -> Result<NodeDigit, String> {
    let result = s.trim().parse::<u16>();

    match result {
        Ok(n) => {
            if (1..=13).contains(&n) {
                Ok(NodeDigit {
                    expr: s.to_string(),
                    value: n,
                })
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
    digit1: NodeDigit,
    #[arg(required = true,value_parser = parse_custom)]
    digit2: NodeDigit,
    #[arg(required = true,value_parser = parse_custom)]
    digit3: NodeDigit,
    #[arg(required = true,value_parser = parse_custom)]
    digit4: NodeDigit,
}

#[derive(Debug, Clone)]
struct Pair {
    first: NodeDigit,
    second: NodeDigit,
}

impl Pair {
    // A "create method" (Associated Function)
    fn combination(&self) -> Vec<NodeDigit> {
        let mut res = Vec::with_capacity(6);
        // A+B
        res.push(NodeDigit {
            expr: format!("({} + {})", self.first.expr, self.second.expr),
            value: self.first.value + self.second.value,
        });
        // A-B, B-A
        if self.first.value >= self.second.value {
            res.push(NodeDigit {
                expr: format!("({} - {})", self.first.expr, self.second.expr),
                value: self.first.value - self.second.value,
            });
        }

        if self.second.value > self.first.value {
            res.push(NodeDigit {
                expr: format!("({} - {})", self.second.expr, self.first.expr),
                value: self.second.value - self.first.value,
            });
        }
        // A*B
        res.push(NodeDigit {
            expr: format!("({} * {})", self.first.expr, self.second.expr),
            value: self.first.value * self.second.value,
        });
        // A/B, B/A
        if self.second.value != 0 && self.first.value.is_multiple_of(self.second.value) {
            res.push(NodeDigit {
                expr: format!("({} / {})", self.first.expr, self.second.expr),
                value: self.first.value / self.second.value,
            });
        }

        if self.first.value != 0 && self.second.value.is_multiple_of(self.first.value) {
            res.push(NodeDigit {
                expr: format!("({} / {})", self.second.expr, self.first.expr),
                value: self.second.value / self.first.value,
            });
        }

        res
    }
}

fn recursive_solve(v: &[NodeDigit]) -> Result<NodeDigit, ()> {
    if v.len() == 1 {
        if v[0].value == TARGET {
            return Ok(v[0].clone());
        }
    } else {
        let length = v.len();
        let mut i = 0;
        while i < length - 1 {
            let mut j = i + 1;
            while j < length {
                let current_pair = Pair {
                    first: v[i].clone(),
                    second: v[j].clone(),
                };

                let mut temp_v: Vec<NodeDigit> = Vec::with_capacity(3);

                for (n, item) in v.iter().enumerate().take(length) {
                    if n == i || n == j {
                        continue;
                    } else {
                        temp_v.push(item.clone());
                    }
                }

                let c = current_pair.combination();
                for t in c {
                    let mut new_temp_v = temp_v.clone();
                    new_temp_v.push(t);
                    match recursive_solve(&new_temp_v) {
                        Ok(r) => return Ok(r),
                        Err(_) => continue,
                    }
                }
                j += 1;
            }
            i += 1;
        }
    }
    Err(())
}

fn main() {
    let args = Args::parse();
    let four_digits: Vec<NodeDigit> = vec![args.digit1, args.digit2, args.digit3, args.digit4];

    match recursive_solve(&four_digits) {
        Ok(n) => {
            println!("24 found!");
            println!("{}", n.expr);
        }
        Err(_) => {
            println!("24 not found!");
        }
    }
}
