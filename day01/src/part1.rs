use std::collections::HashMap;

fn main() {
    let input = include_str!("../input.txt");
    println!("{}", run(input.trim()))
}

fn run(input: &str) -> usize {
    let ids: HashMap<usize, usize> = input.lines().fold(HashMap::new(), |mut acc, number| {
        *acc.entry(number.parse::<usize>().unwrap()).or_insert(0) += 1;

        acc
    });

    let mut sorted: Vec<(&usize, &usize)> = ids.iter().collect();
    sorted.sort_by(|(_, a), (_, b)| a.cmp(b).reverse());

    sorted.iter().take(3).fold(1, |mut acc, (number, _)| {
        acc *= **number;

        acc
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_this_works_its_going_to_be_brilliant() {
        assert_eq!(
            186276,
            run("57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76")
        );
    }
}
