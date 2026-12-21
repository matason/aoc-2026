fn main() {
    let input = include_str!("../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> usize {
    let mut waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v']
        .into_iter()
        .cycle()
        .skip(1);

    input.chars().fold(0, |mut acc, waypoint| {
        loop {
            acc += 1;

            if waypoints.next().unwrap() == waypoint {
                break;
            }
        }

        acc
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_obbvb() {
        assert_eq!(16, run("obbvb"));
    }

    #[test]
    fn test_roygbv() {
        assert_eq!(11, run("roygbv"));
    }

    #[test]
    fn test_vbgyor() {
        assert_eq!(30, run("vbgyor"));
    }

    #[test]
    fn test_vvvvvv() {
        assert_eq!(35, run("vvvvvv"));
    }
}
