use std::io::{self, Error};

fn main() -> io::Result<()> {
    let strings = io::stdin()
        .lines()
        .map(|l| l.unwrap())
        .collect::<Vec<String>>();
    let lines = parse_lines(&strings.iter().map(|s| s.as_str()).collect::<Vec<&str>>())?;

    println!("The simple password is {}", count_zeroes_stops(&lines)?);
    println!("The advanced password is {}", count_zeroes_passes(&lines)?);
    Ok(())
}

fn parse_lines(lines: &[&str]) -> Result<Vec<i32>, Error> {
    lines
        .iter()
        .filter_map(|line| {
            if *line == "" {
                return None;
            }

            let mut chars = line.chars();
            let dir = chars.next().unwrap();
            let count = chars.as_str().parse::<i32>().unwrap();

            Some(match dir {
                'L' => Ok(-count),
                'R' => Ok(count),
                _ => Err(Error::other(format!("Invalid input direction {}", dir))),
            })
        })
        .collect()
}

fn count_zeroes_stops(instructions: &[i32]) -> Result<i32, Error> {
    let mut zeroes = 0;
    let mut current = 50;

    for count in instructions {
        current = (current + count).rem_euclid(100);

        if current == 0 {
            zeroes += 1;
        }
    }

    Ok(zeroes)
}

fn count_zeroes_passes(instructions: &[i32]) -> Result<i32, Error> {
    let mut zeroes = 0;
    let mut current = 50;

    for count in instructions {
        let mut was_zero = current == 0;
        current += count;

        if *count < 0 {
            while current < 0 {
                current += 100;
                if !was_zero {
                    zeroes += 1;
                } else {
                    was_zero = false;
                }
            }
            if current == 0 {
                zeroes += 1;
            }
        } else {
            while current > 99 {
                current -= 100;
                zeroes += 1;
            }
        }
    }

    Ok(zeroes)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82
";

    const TEST: &str = "
R250
L200
R200
";

    #[test]
    fn simple() {
        let lines = parse_lines(&EXAMPLE.lines().collect::<Vec<&str>>()).unwrap();
        assert_eq!(count_zeroes_stops(&lines).unwrap(), 3);
    }

    #[test]
    fn advanced() {
        let lines = parse_lines(&EXAMPLE.lines().collect::<Vec<&str>>()).unwrap();
        assert_eq!(count_zeroes_passes(&lines).unwrap(), 6);

        let lines = parse_lines(&TEST.lines().collect::<Vec<&str>>()).unwrap();
        assert_eq!(count_zeroes_passes(&lines).unwrap(), 7);
    }
}
