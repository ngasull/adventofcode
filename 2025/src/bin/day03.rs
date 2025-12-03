fn main() {
    let banks =
        parse(&std::fs::read_to_string("src/bin/day03/input").expect("Couldn't read input"));

    println!("The simple result is {}", simple(&banks));
    println!("The advanced result is {}", advanced(&banks, 12));
}

fn parse(input: &str) -> Vec<Vec<u8>> {
    input
        .split('\n')
        .map(|r| r.chars().map(|c| c.to_digit(10).unwrap() as u8).collect())
        .collect()
}

fn simple(banks: &[Vec<u8>]) -> u64 {
    banks
        .iter()
        .map(|bank| {
            let first = bank.iter().take(bank.len() - 1).max().unwrap();
            let first_index = bank
                .iter()
                .enumerate()
                .find_map(|(i, v)| if v == first { Some(i) } else { None })
                .unwrap();
            let second = bank.iter().skip(first_index + 1).max().unwrap();

            10 * *first as u64 + *second as u64
        })
        .sum()
}

fn advanced(banks: &[Vec<u8>], n_batteries: usize) -> u64 {
    banks.iter().map(|bank| jolt(&bank, n_batteries - 1)).sum()
}

fn jolt(bank: &[u8], n: usize) -> u64 {
    let max = bank.iter().take(bank.len() - n).max().unwrap();
    let index = bank
        .iter()
        .enumerate()
        .find_map(|(i, v)| if v == max { Some(i) } else { None })
        .unwrap();

    let added_joltage = ((10 as u64).pow(n as u32)) * *max as u64;
    if n > 0 {
        let remaining_batteries = bank.iter().skip(index + 1).cloned().collect::<Vec<u8>>();
        added_joltage + jolt(&remaining_batteries, n - 1)
    } else {
        added_joltage
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "987654321111111
811111111111119
234234234234278
818181911112111";

    #[test]
    fn test_simple() {
        let banks = parse(EXAMPLE);
        assert_eq!(simple(&banks), 357);
    }

    #[test]
    fn test_advanced() {
        let banks = parse(EXAMPLE);
        assert_eq!(advanced(&banks, 2), 357);
        assert_eq!(advanced(&banks, 12), 3121910778619);
    }
}
