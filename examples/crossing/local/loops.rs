//! @ref LLP 0049.004#revision — ordinary optimized Rust controls.
//! Keep the slice length in its natural Rust representation.
#[inline(never)]
pub fn braid(data: &mut [u64]) -> u64 {
    let [first, second, rest @ ..] = data else {
        return 1;
    };
    let (mut a, mut b) = (*first, *second);
    for word in rest {
        if *word == 0 {
            return 0;
        }
        a ^= *word;
        b = b.wrapping_add(a);
        *word = b;
    }
    1
}

#[inline(never)]
pub fn integrate(data: &mut [u64]) -> u64 {
    let (mut velocity, mut position) = (0u64, 0u64);
    for delta in data {
        velocity = velocity.wrapping_add(*delta);
        position = position.wrapping_add(velocity);
        *delta = position;
    }
    position
}

#[cfg(test)]
#[test]
fn result_and_all_edits() {
    fn parse(s: &str) -> Vec<u64> {
        let fields = s.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
        if fields.is_empty() {
            return vec![];
        }
        fields.split(',').map(|x| x.parse().unwrap()).collect()
    }
    let cases = std::fs::read_to_string("oracle.cases").unwrap();
    let f = match std::fs::read_to_string("function").unwrap().as_str() {
        "integrate" => integrate,
        "braid" => braid,
        other => panic!("{other}"),
    };
    assert_eq!(cases.lines().count(), 3288);
    for line in cases.lines() {
        let mut fields = line.split_whitespace();
        let mut data = parse(fields.next().unwrap());
        assert_eq!(fields.next(), Some("=>"));
        let status = fields.next().unwrap().parse::<u64>().unwrap();
        assert_eq!(f(&mut data), status);
        assert_eq!(data, parse(fields.next().unwrap()));
        assert!(fields.next().is_none());
    }
}
