fn main() {
    let input = include_str!("../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(0, run(""));
    }
}

