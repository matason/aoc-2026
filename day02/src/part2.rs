use std::{convert::Infallible, str::FromStr};

#[derive(Debug)]
struct Instructions {
    waypoints: Vec<(char, usize)>,
}

impl FromStr for Instructions {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Instructions {
            waypoints: ['r', 'v', 'b', 'g', 'y', 'o']
                .into_iter()
                .filter_map(|waypoint| {
                    let count = s.chars().filter(|&c| c == waypoint).count();

                    (count > 0).then_some((waypoint, count))
                })
                .collect::<Vec<(char, usize)>>(),
        })
    }
}

fn main() {
    let input = include_str!("../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> usize {
    let mut waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v']
        .into_iter()
        .cycle()
        .skip(1);

    input
        .lines()
        .map(|line| Instructions::from_str(line).unwrap())
        .collect::<Vec<Instructions>>()
        .iter()
        .fold(0, |mut acc, instruction| {
            for (waypoint, count) in &instruction.waypoints {
                loop {
                    acc += 1;

                    if waypoints.next().unwrap() == *waypoint {
                        if (count - 1) > 0 {
                            acc += 6 * (count - 1)
                        }

                        break;
                    }
                }
            }

            acc
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rybryb() {
        assert_eq!(32, run("rybryb"));
    }

    #[test]
    fn test_vrvbvg() {
        assert_eq!(33, run("vrvbvg"));
    }

    #[test]
    fn test_groovyyoyo() {
        assert_eq!(55, run("groovyyoyo"));
    }

    #[test]
    fn test_roygbvroygbvroygbv() {
        assert_eq!(103, run("roygbvroygbvroygbv"));
    }
}
