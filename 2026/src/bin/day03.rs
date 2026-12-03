use std::io::{self, Read};

struct Grid {
    lines: Vec<Vec<bool>>,
    size: usize,
}

impl Grid {
    fn parse(input: &str) -> Grid {
        let mut size = None;
        let lines: Vec<Vec<bool>> = input
            .lines()
            .map(|line| {
                if let Some(size) = size {
                    if size != line.len() {
                        panic!("Inconsistent grid size");
                    }
                } else {
                    size = Some(line.len())
                }

                line.chars()
                    .map(|c| match c {
                        '.' => false,
                        '#' => true,
                        _ => panic!("Can't parse grid character {}", c),
                    })
                    .collect()
            })
            .collect();
        Grid {
            size: lines.len(),
            lines,
        }
    }

    /*
        The train comes to a stop in a large, misty forest. The Elves are here for petrichor, and they need the highest quality petrichor possible. The best petrichor comes from natural forests, but the Elves are having trouble remembering whether this part of the forest is natural or artificial.

        The local afforestation protocols call for trees in artificial forests to be somewhat evenly spaced, causing them to sometimes appear in predictable arrangements. Even if the forest has been left unattended for a while, these predictable arrangements can sometimes still be detected.

        That's where you come in. The Elves hand you a map of all of the trees in the area (your puzzle input).

        The map is a grid where each position either contains a tree (#) or just ground (.). Your job is to count the number of times that four trees occur exactly at the four corners of a grid-aligned square.

        (Examples have been translated to tests)

        Analyze your map of all the trees in the area. How many squares does the map contain?
    */
    fn count_squares_1(&self) -> u32 {
        let mut count = 0;

        let mut y1: usize = 0;
        for line in &self.lines {
            let indices = line
                .iter()
                .enumerate()
                .filter_map(|(i, &b)| if b { Some(i) } else { None });

            let mut prev_indices = Vec::new();
            for x2 in indices {
                for &x1 in &prev_indices {
                    let y2: usize = y1 + x2 - x1;
                    if y2 < self.size && self.lines[y2][x1] && self.lines[y2][x2] {
                        count += 1
                    }
                }
                prev_indices.push(x2);
            }

            y1 += 1;
        }

        count as u32
    }

    /*
       As you're finishing your analysis, one of the Elves points out that the local afforestation protocols don't actually require that the trees be planted in a grid-aligned way. The resulting squares might be rotated!

       Your job is once again to count squares, but now, you'll need to include squares at any rotation. For example, see tests.

       Analyze your map again. Allowing for rotated squares, how many squares does the map contain?
    */
    fn count_squares_2(&self) -> u32 {
        let grid_size = self.size as i32;
        let mut double_count = 0;

        let mut prev_points: Vec<(i32, i32)> = Vec::new();
        for (y, line) in self.lines.iter().enumerate() {
            let y = y as i32;
            let indices = line
                .iter()
                .enumerate()
                .filter_map(|(i, &b)| if b { Some(i as i32) } else { None });

            for x in indices {
                for &(px, py) in &prev_points {
                    let px2 = px - (y - py);
                    let py2 = py + (x - px);
                    let x2 = x - (y - py);
                    let y2 = y + (x - px);
                    if px2 >= 0
                        && px2 < grid_size
                        && py2 >= 0
                        && py2 < grid_size
                        && x2 >= 0
                        && x2 < grid_size
                        && y2 >= 0
                        && y2 < grid_size
                        && self.lines[py2 as usize][px2 as usize]
                        && self.lines[y2 as usize][x2 as usize]
                    {
                        double_count += 1
                    }
                }

                prev_points.push((x, y));
            }
        }

        (double_count / 2) as u32 // This simple algorithm matches squares twice: two checked sides satisfy
    }
}

fn main() -> io::Result<()> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let grid = Grid::parse(&input);

    println!("Part 1 count: {}", grid.count_squares_1());
    println!("Part 2 count: {}", grid.count_squares_2());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(
            Grid::parse(
                &"\
#...#
.....
.....
.....
#...#"
            )
            .count_squares_1(),
            1
        );
        assert_eq!(
            Grid::parse(
                &"\
.#..#
.....
.....
.#..#
....."
            )
            .count_squares_1(),
            1
        );
        assert_eq!(
            Grid::parse(
                &"\
.....
.....
.##..
.##..
....."
            )
            .count_squares_1(),
            1
        );
        assert_eq!(
            Grid::parse(
                &"\
#.###
.##.#
##.##
.#.#.
.##.#"
            )
            .count_squares_1(),
            1
        );

        assert_eq!(
            Grid::parse(
                &"\
#..#
.##.
.##.
#..#"
            )
            .count_squares_1(),
            2
        );
        assert_eq!(
            Grid::parse(
                &"\
#...#
.....
..#.#
.....
#.#.#"
            )
            .count_squares_1(),
            2
        );
        assert_eq!(
            Grid::parse(
                &"\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            )
            .count_squares_1(),
            2
        );
        assert_eq!(
            Grid::parse(
                &"\
.##..
.##.#
.....
#.##.
..##."
            )
            .count_squares_1(),
            2
        );

        assert_eq!(
            Grid::parse(
                &"\
#.#.#
.....
#.#.#
.....
#.#.#"
            )
            .count_squares_1(),
            5
        );

        assert_eq!(
            Grid::parse(
                &"\
#####
#####
#####
#####
#####"
            )
            .count_squares_1(),
            30
        );
    }

    #[test]
    fn example_2() {
        assert_eq!(
            Grid::parse(
                &"\
#...#
.....
.....
.....
#...#"
            )
            .count_squares_2(),
            1
        );
        assert_eq!(
            Grid::parse(
                &"\
.#...
....#
.....
#....
...#."
            )
            .count_squares_2(),
            1
        );
        assert_eq!(
            Grid::parse(
                &"\
..#..
.....
#...#
.....
..#.."
            )
            .count_squares_2(),
            1
        );
        assert_eq!(
            Grid::parse(
                &"\
....#..
.......
#......
.......
......#
.......
..#...."
            )
            .count_squares_2(),
            1
        );

        assert_eq!(
            Grid::parse(
                &"\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            )
            .count_squares_2(),
            6
        );
        assert_eq!(
            Grid::parse(
                &"\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            )
            .count_squares_2(),
            6
        );

        assert_eq!(
            Grid::parse(
                &"\
#.###
.##.#
##.##
.#.#.
.##.#"
            )
            .count_squares_2(),
            5
        );

        assert_eq!(
            Grid::parse(
                &"\
#######
#######
#######
#######
#######
#######
#######"
            )
            .count_squares_2(),
            196
        );
    }
}
