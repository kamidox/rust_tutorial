use std::num::ParseFloatError;
use std::str::FromStr;

#[derive(Debug)]
struct Circle {
    radius: i32,
}

impl FromStr for Circle {
    type Err = ParseFloatError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().parse::<f64>() {
            Ok(num) => Ok(Circle{ radius: num.round() as i32 }),
            Err(e) => Err(e),
        }
    }
}

fn main() {
    let radius = "    3.7 ";
    let circle: Result<Circle, _> = radius.parse();
    println!("{:?}", circle);
}
