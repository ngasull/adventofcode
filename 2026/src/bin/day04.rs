use std::io;

#[derive(Clone, Copy, Debug, PartialEq)]
enum BarColor {
    R,
    O,
    Y,
    G,
    B,
    V,
}

#[derive(Clone, Copy)]
enum Bar {
    Color(BarColor),
    Illegible,
}

impl From<char> for Bar {
    fn from(value: char) -> Self {
        match value {
            'r' => Bar::Color(BarColor::R),
            'o' => Bar::Color(BarColor::O),
            'y' => Bar::Color(BarColor::Y),
            'g' => Bar::Color(BarColor::G),
            'b' => Bar::Color(BarColor::B),
            'v' => Bar::Color(BarColor::V),
            _ => Bar::Illegible,
        }
    }
}

impl Into<char> for &Bar {
    fn into(self) -> char {
        match self {
            Bar::Color(BarColor::R) => 'r',
            Bar::Color(BarColor::O) => 'o',
            Bar::Color(BarColor::Y) => 'y',
            Bar::Color(BarColor::G) => 'g',
            Bar::Color(BarColor::B) => 'b',
            Bar::Color(BarColor::V) => 'v',
            _ => '?',
        }
    }
}

struct BarCode(Vec<Bar>);

impl From<&str> for BarCode {
    fn from(value: &str) -> Self {
        BarCode(value.chars().map(|c| c.into()).collect())
    }
}

impl Into<String> for &BarCode {
    fn into(self) -> String {
        self.0.iter().map(|c| -> char { c.into() }).collect()
    }
}

impl BarCode {
    fn shortest_instructions(&self) -> String {
        let BarCode(bars) = self;

        for l in 1..bars.len() {
            let mut candidate: Vec<Bar> = std::iter::repeat_n(Bar::Illegible, l).collect();
            for (i, b) in bars.iter().enumerate() {
                let candidate_i = i % candidate.len();
                let checked = candidate.get(candidate_i).unwrap();
                if let Bar::Color(c) = b {
                    match checked {
                        Bar::Color(cc) => {
                            if *c != *cc {
                                break;
                            }
                        }
                        _ => candidate[candidate_i] = *b,
                    }
                }

                if i == bars.len() - 1 {
                    return (&BarCode(candidate)).into();
                }
            }
        }

        self.into()
    }
}

/*
 * The ever-growing train slowly rolls to a stop near an array of shipping containers at the top secret North Pole port. Although these containers surely hold many useful things, the Elves are specifically looking for a shipment of parabolas.
 * The shipping containers are normally well-organized, but things have fallen into mild disarray due to the recent weather. Even the barcodes on the shipping containers have been too damaged to read clearly!
 * You'll need to repair the shipping container barcodes before you can track down the parabolas. You go to make a list of all of the existing barcodes, but one of the Elves seems to have anticipated this situation and has already put together the list (your puzzle input) for you.
 * Each line of text in the list represents a single barcode. Barcodes consist of an ordered list of any of six colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
 * However, none of the barcodes are in good condition, and parts of the barcodes can't be read at all; whenever a color can't be determined, a question mark (?) is given instead.
 * Because of the damage, all of the barcodes need to be reprinted. There is a barcode printer available, but it costs money to use due to a licensing agreement nobody can quite remember.
 * Strangely, the barcode printer charges money per instruction and not based on the length of the barcode being printed. Each instruction consists of a single color, and once you push "print", it will repeat that list of instructions until it has produced a barcode of the desired length. (Once a barcode is printed, the printer's memory is cleared automatically, so you can't reuse instructions between barcodes.)
 * Figure out the fewest number of instructions required to reprint each barcode in the list. What is the total number of required instructions?
 */
fn total_instructions_1<'a>(input: impl Iterator<Item = &'a str>) -> u16 {
    input
        .map(|l| BarCode::from(l).shortest_instructions().len() as u16)
        .fold(0, |a, b| a + b)
}

/*
 * You give the Elves the barcode printer instructions, but there seems to have been a miscommunication. That document they gave you wasn't a list of barcodes - it was one barcode. They aren't sure how all the random newlines got in there.
 * Start by removing all of the newlines in your document; this will leave you with the actual, very long barcode that needs reprinting.
 * You still need to find the shortest sequence of instructions which causes the printer to eventually produce the barcode.
 * What is the fewest number of instructions required to reprint the single giant barcode?
 */
fn total_instructions_2<'a>(input: impl Iterator<Item = &'a str>) -> u16 {
    let mut code = String::new();
    for i in input {
        code.push_str(i);
    }
    total_instructions_1(vec![code.as_str()].into_iter())
}

fn main() -> io::Result<()> {
    let input: Vec<String> = io::stdin().lines().map(|l| l.unwrap()).collect();
    println!(
        "Part 1 minimum instructions: {}",
        total_instructions_1(input.iter().map(String::as_str))
    );
    println!(
        "Part 2 minimum instructions: {}",
        total_instructions_2(input.iter().map(String::as_str))
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(BarCode::from("rgbrgbrgbr").shortest_instructions(), "rgb");
        assert_eq!(BarCode::from("?rv").shortest_instructions(), "vr");
        assert_eq!(
            BarCode::from("o??v???y").shortest_instructions().len(),
            "ovyvo".len()
        );
        assert_eq!(
            BarCode::from("??bg?v??").shortest_instructions().len(),
            "bvbg".len()
        );
        assert_eq!(BarCode::from("??b?????").shortest_instructions(), "b");
        assert_eq!(BarCode::from("???").shortest_instructions().len(), 1);

        assert_eq!(
            total_instructions_1(
                "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???"
                .lines()
            ),
            16
        );
    }

    #[test]
    fn example_2() {
        assert_eq!(
            total_instructions_2(
                "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"
                    .lines()
            ),
            16
        );
    }
}
