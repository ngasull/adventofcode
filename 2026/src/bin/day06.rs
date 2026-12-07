use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
struct Node {
    value: u16,
    next_in_col: Option<u16>,
}

#[derive(Clone, Default)]
struct Connections {
    links: HashMap<u16, HashSet<u16>>,
    visited: HashSet<u16>,
}

impl Connections {
    fn parse<'a>(input: impl Iterator<Item = &'a str>) -> Connections {
        let mut connections = Connections::default();
        for input in input {
            let (n, cs) = input.split_at(input.find('-').unwrap());
            let cs = &cs[1..]; // Remove leading '-'
            let targets = cs.split(',').map(|c| c.parse().unwrap()).collect();
            connections.links.insert(n.parse().unwrap(), targets);
        }

        // Track connections in both ways
        for (n, cs) in connections.links.clone() {
            for c in cs.iter() {
                if let Some(backlinks) = connections.links.get_mut(c) {
                    backlinks.insert(n);
                } else {
                    connections.links.insert(*c, HashSet::from([n]));
                }
            }
        }

        connections
    }

    fn visit(&mut self, value: &u16) {
        self.visited.insert(*value);
    }

    fn remaining_neighbors(&self, value: &u16) -> impl Iterator<Item = &u16> {
        self.links
            .get(value)
            .into_iter()
            .flatten()
            .filter(|c| !self.visited.contains(c))
    }
}

struct Grid(Vec<Vec<u16>>);

impl Grid {
    fn parse<'a>(input: impl Iterator<Item = &'a str>) -> Vec<Grid> {
        let connections = Connections::parse(input);
        let possible_origins = connections
            .links
            .iter()
            .filter_map(|(n, cs)| if cs.len() == 2 { Some(*n) } else { None })
            .collect::<Vec<_>>();

        possible_origins
            .into_iter()
            .map(|origin| {
                let mut connections = connections.clone();
                let mut rows: Vec<Vec<u16>> = Vec::new();
                let mut prev_nodes: Option<Vec<Node>> = None;

                // Rows construction
                while rows.is_empty() || rows.len() < rows.get(0).unwrap().len() {
                    let first = prev_nodes
                        .iter()
                        .map(|ns| ns.into_iter().next().unwrap().next_in_col.unwrap())
                        .next()
                        .unwrap_or(origin);

                    let mut nodes: Vec<Node> = Vec::new();
                    let mut next = Some(first);
                    let mut reached_end = false;

                    // Columns construction
                    while let Some(current) = next {
                        next = None;
                        connections.visit(&current);

                        let mut next_in_col = None;
                        for n in connections.remaining_neighbors(&current) {
                            if let Some(prev_nodes) = prev_nodes.as_ref() {
                                // Subsequent rows: next is the neighbor that is expected by previous row
                                match prev_nodes.get(nodes.len() + 1) {
                                    Some(prev_node) if prev_node.next_in_col.unwrap() == *n => {
                                        next = Some(*n)
                                    }
                                    _ => next_in_col = Some(*n),
                                }
                            } else {
                                // First row: next node has 2 remaining connections, last of row has 1
                                match connections.remaining_neighbors(&n).count() {
                                    1 => {
                                        next = Some(*n);
                                        reached_end = true;
                                    }
                                    2 => {
                                        // First node has 2 2-remaining-connections neighbors (so this branch matches twice)
                                        if reached_end || next.is_some() {
                                            next_in_col = Some(*n);
                                        } else {
                                            next = Some(*n);
                                        }
                                    }
                                    3 => next_in_col = Some(*n),
                                    _ => (),
                                }
                            }
                        }

                        nodes.push(Node {
                            value: current,
                            next_in_col,
                        });
                    }

                    rows.push(nodes.iter().map(|n| n.value).collect());
                    prev_nodes = Some(nodes);
                }

                Grid(rows)
            })
            .collect()
    }

    fn find(&self, &id: &u16) -> Option<(usize, usize)> {
        for (y, row) in self.0.iter().enumerate() {
            for (x, col) in row.iter().enumerate() {
                if *col == id {
                    return Some((x, y));
                }
            }
        }
        None
    }
}

/*
 * Visibility from the storms is so bad that you don't even notice the towering control tower until you're almost right next to it. Although there haven't been any planes in or out recently, an entire delivery of pixie dust is still here from one of the last planes that made it in. Since it's not a very safe substance to handle, the Elves shoo you away while they transfer it to the train.
 * Because no planes are flying, the airfield staff are taking this opportunity to install a completely new airfield lighting system. The lighting system is a large, square grid of lights; each light is connected to the orthogonally (not diagonally) adjacent lights by wires.
 * There's just one problem: the lighting system is currently all tangled up, and the Elves are having trouble untangling it. Fortunately, it comes with an instruction manual (your puzzle input) which describes which lights are connected to which other lights.
 * For example, suppose you had the following instruction manual:
 * 7-8
 * 6-9,8
 * 1-4,6
 * 5-7,6,2
 * 9-2,4
 * 3-1
 * 8-3
 * Each line of text contains the ID of a light, a dash, and then a comma-separated list of other light IDs that the first light is connected to. So, the line 7-8 means "light 7 is connected to light 8", while the line 5-7,6,2 means "light 5 is connected to light 7, light 6, and light 2" (but says nothing about whether lights 7, 6, or 2 are connected with each other). Connections aren't directional; 1-2 means the same thing as 2-1.
 * Visually, the above example unfolds into the following shape:
 * 4--9--2
 * |  |  |
 * 1--6--5
 * |  |  |
 * 3--8--7
 * To begin, the Elves would like to know the ID of the light which is exactly in the middle of the grid. In the above example, the ID of the light in the middle of the grid is 6.
 * Analyze the wire connections described in the instruction manual. What is the ID of the light which is exactly in the middle of the grid?
 */
fn grid_center<'a>(input: impl Iterator<Item = &'a str>) -> u16 {
    let grid = Grid::parse(input).into_iter().next().unwrap();
    let size = grid.0.len();
    if size % 2 != 1 {
        panic!("Exercise only works on odd squares (got size {size})");
    }
    *grid.0.get(size / 2).unwrap().get(size / 2).unwrap()
}

/*
 * Based on your analysis, the Elves start to untangle the giant grid of lights and wires. Directly connected lights are all the same distance apart, and the wires neatly form squares with lights at the corners. However, they quickly realize a new problem: they don't know the correct orientation for the grid!
 * Fortunately, the lighting system also comes with a method that can be used to set up the grid in exactly the correct orientation by putting the lights with IDs 1, 2, and 3 at specific coordinates:
 * - The light with ID 1 goes at coordinates 47,30.
 * - The light with ID 2 goes at coordinates 29,59.
 * - The light with ID 3 goes at coordinates 56,35.
 * After flipping and rotating the grid appropriately to line up those lights at the necessary positions, the lighting system is correctly oriented.
 * In the above example, if you were to instead place the light with ID 1 at 11,20, place the light with ID 2 at 10,22, and place the light with ID 3 at 12,20, then the light with ID 7 would end up at coordinates 12,22. (This example uses much smaller coordinates for light IDs 1, 2, and 3 because it unfolds into a much smaller shape than your actual input. Your actual input should use the three coordinates in the list above.)
 * Once the lighting system is correctly positioned, what are the coordinates of the light with ID 2026?
 */
fn coordinates_2026<'a>(input: impl Iterator<Item = &'a str>) -> (usize, usize) {
    for ref grid @ Grid(ref rows) in Grid::parse(input) {
        let (x1, y1) = grid.find(&1).unwrap();
        let (origin_x, origin_y) = (47 - x1 as i16, 30 - y1 as i16);

        let (x2, y2) = (29 - origin_x, 59 - origin_y);
        let (x3, y3) = (56 - origin_x, 35 - origin_y);

        if x2 >= 0 && y2 >= 0 && x3 >= 0 && y3 >= 0 {
            let id2 = rows
                .get(y2 as usize)
                .and_then(|cols| cols.get(x2 as usize))
                .map(|id| *id);
            let id3 = rows
                .get(y3 as usize)
                .and_then(|cols| cols.get(x3 as usize))
                .map(|id| *id);

            if id2 == Some(2) && id3 == Some(3) {
                let (x, y) = grid.find(&2026).expect("Can't find 2026");
                return (
                    (x as i16 + origin_x) as usize,
                    (y as i16 + origin_y) as usize,
                );
            }
        }
    }
    panic!("No grid matches expected coordinates");
}

fn main() -> std::io::Result<()> {
    let input: Vec<String> = std::io::stdin().lines().map(|l| l.unwrap()).collect();
    println!(
        "Number in the center of the grid: {}",
        grid_center(input.iter().map(String::as_str))
    );

    let (x, y) = coordinates_2026(input.iter().map(String::as_str));
    println!("2026 coordinates: {x},{y}");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(
            grid_center(
                "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
                .lines()
            ),
            6
        );
    }
}
