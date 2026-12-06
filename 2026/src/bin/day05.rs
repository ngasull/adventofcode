use std::{
    collections::HashSet,
    fmt::Display,
    io::{self, Read},
    str::from_utf8,
};

// u8s are actual byte characters
#[derive(Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

fn parse(input: &str) -> Vec<Button> {
    let mut buttons = Vec::new();
    let mut chars = input.chars();
    loop {
        match chars.next() {
            Some('[') => {
                let button_str = chars.by_ref().take_while(|&c| c != ']').collect::<String>();
                buttons.push(match button_str.as_str() {
                    "bksp" => Button::Backspace,
                    "oct" => Button::Octal,
                    _ => match button_str.as_bytes() {
                        [b'*', a] => Button::Multiply(*a),
                        [b'/', a] => Button::Divide(*a),
                        [a @ b'0'..=b'9', b'-', b'>', b @ b'0'..=b'9'] => Button::Replace(*a, *b),
                        [a @ b'0'..=b'9'] => Button::Append(*a),
                        _ => panic!("Unexpected button: {button_str}"),
                    },
                });
            }
            Some(_) => (),
            None => return buttons,
        }
    }
}

struct State(u32);

impl Default for State {
    fn default() -> Self {
        Self(0)
    }
}

impl Display for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Into<u32> for State {
    fn into(self) -> u32 {
        self.0
    }
}

impl State {
    fn push(mut self, &button: &Button) -> Self {
        self.0 = match button {
            Button::Append(a) => {
                let a = a - b'0';
                if self.0 == 0 {
                    a as u32
                } else {
                    format!("{}{}", self, a).parse().unwrap()
                }
            }
            Button::Multiply(a) => self.0 * (a - b'0') as u32,
            Button::Divide(a) => self.0 / (a - b'0') as u32,
            Button::Replace(a, b) => from_utf8(
                self.0
                    .to_string()
                    .as_bytes()
                    .iter()
                    .map(|&c| if c == a { b } else { c })
                    .collect::<Vec<u8>>()
                    .as_ref(),
            )
            .unwrap()
            .parse()
            .unwrap(),
            Button::Octal => format!("{:o}", self.0).parse().unwrap(),
            Button::Backspace => {
                let str = self.0.to_string();
                if str.len() > 1 {
                    str.as_str()[0..(str.len() - 1)].parse().unwrap()
                } else {
                    0
                }
            }
        };
        self
    }
}

/*
 * You exit the mountain pass and turn the corner to arrive at some kind of large manufacturing facility. Although the facility produces a vast assortment of useful components, what you're here for today is multiple large tanks of magic smoke.
 * The Elves don't need any help loading the magic smoke onto the train, so you spend a few minutes exploring the interesting machines in the facility. In one room, a group of Elves is struggling to operate what appears to be a normal microwave.
 * As you approach, you discover that the Elves are just trying to figure out how to input the appropriate cook time for their lunch. Once you're close enough to read the button labels, you immediately realize the problem: this isn't actually a normal microwave at all. It's a fancy microwave.
 * Fancy microwaves are similar to normal microwaves. They have a screen which can display digits, and they have buttons that let you input the cook time. However, one important difference is that fancy microwaves have unusual buttons (for optimized product experience ergonomics, apparently).
 * The screen initially displays the value 0. The available buttons (your puzzle input) might be any of the following, where A and B are placeholders for numbers:
 * - [A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
 * - [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
 * - [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
 * - [A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
 * - [oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
 * - [bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.
 * Rather than call you every time they want to cook something in the microwave, the Elves would like to know every number that they can reach with at most three button presses (starting from the screen displaying 0).
 */
fn sum_reachable_numbers_1(input: &str) -> u32 {
    let buttons = parse(input);
    let mut reachable_numbers: HashSet<u32> = HashSet::new();
    reachable_numbers.insert(0);

    for b1 in buttons.iter() {
        for b2 in buttons.iter() {
            for b3 in buttons.iter() {
                reachable_numbers.insert(State::default().push(b1).push(b2).push(b3).into());
            }
        }
    }

    reachable_numbers.into_iter().fold(0, |a, b| a + b)
}

/*
 * Sometimes, when their code is compiling, the Elves have time for more than three button presses. They'd like to know every number they can make using the buttons on the fancy microwave.
 * Of course, even fancy microwaves have limits, regardless of what the fancy salespeople want you to believe. In this case, the fancy microwave's screen can only display at most four digits. As a safety feature, if a button would cause the value displayed by the screen to exceed four digits, that button instead does nothing.
 * So, if the displayed value were 4096, pushing [*2] would change the value to 8192. However, pushing [*2] while the screen shows 8192 would have no effect, leaving the displayed value as 8192.
 * What is the sum of every number reachable in any number of button presses?
 */
fn sum_reachable_numbers_2(input: &str) -> u32 {
    let buttons = parse(input);
    let mut reachable_numbers: HashSet<u32> = HashSet::new();
    reachable_numbers.insert(0);

    let mut prev_count = 0;
    while prev_count < reachable_numbers.len() {
        prev_count = reachable_numbers.len();
        for n in reachable_numbers.clone() {
            for b in buttons.iter() {
                let candidate = State(n).push(b).into();
                if candidate < 10000 {
                    reachable_numbers.insert(candidate);
                }
            }
        }
    }

    reachable_numbers.into_iter().fold(0, |a, b| a + b)
}

fn main() -> io::Result<()> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    println!(
        "Summed reachable numbers with 3 pushes: {}",
        sum_reachable_numbers_1(input.as_str())
    );
    println!(
        "Summed reachable numbers with any number of pushes: {}",
        sum_reachable_numbers_2(input.as_str())
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let buttons = parse("[9] [*9] [/2] [1->9] [oct] [bksp]");
        let bs = buttons.as_slice();
        assert_eq!(
            1u32,
            State::default()
                .push(&bs[0])
                .push(&bs[4])
                .push(&bs[5])
                .into()
        );

        assert_eq!(
            sum_reachable_numbers_1("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            4268
        );
    }

    #[test]
    fn example_2() {
        assert_eq!(
            sum_reachable_numbers_2("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            35332647
        );
    }
}
