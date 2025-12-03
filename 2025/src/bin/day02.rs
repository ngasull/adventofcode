use std::ops::RangeInclusive;

fn main() {
    let input = std::fs::read_to_string("src/bin/day02/input").expect("Couldn't read input");
    let ranges = parse(&input);

    println!("The simple result is {}", simple(&ranges));
    println!("The advanced result is {}", advanced(&ranges));
}

fn parse(input: &str) -> Vec<RangeInclusive<u64>> {
    input
        .split(',')
        .map(|r| {
            let mut s = r.split('-');
            let start = s.next().unwrap().parse::<u64>().unwrap();
            let en = s.next().unwrap();
            let end = en
                .parse::<u64>()
                .map_err(|e| {
                    println!("Invalid {}", en);
                    e
                })
                .unwrap();
            start..=end
        })
        .collect()
}

fn simple(ranges: &[RangeInclusive<u64>]) -> u64 {
    let mut invalid_sum = 0;

    for range in ranges {
        for id in range.clone() {
            let id_str = id.to_string();
            if id_str.len() % 2 == 0 {
                let (left, right) = id_str.split_at(id_str.len() / 2);
                if left == right {
                    invalid_sum += id;
                }
            }
        }
    }

    invalid_sum
}

fn advanced(ranges: &[RangeInclusive<u64>]) -> u64 {
    let mut invalid_sum = 0;

    for range in ranges {
        for id in range.clone() {
            let id_str = id.to_string();
            let len = id_str.len();

            for i in 2..=len {
                if len % i == 0 {
                    let size = len / i;
                    let first = &id_str[0..size];
                    if (1..i).all(|i| &id_str[(size * i)..(size * (i + 1))] == first) {
                        invalid_sum += id;
                        break;
                    }
                }
            }
        }
    }

    invalid_sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

    #[test]
    fn test_simple() {
        let ranges = parse(&EXAMPLE);
        assert_eq!(simple(&ranges), 1227775554);
    }

    #[test]
    fn test_advanced() {
        let ranges = parse(&EXAMPLE);
        assert_eq!(advanced(&ranges), 4174379265);
    }
}
