fn find(xs: &[u64], key: u64) -> usize {
    // its place, or xs.len() if it is not there
    let mut from = 0;
    let mut to = xs.len();
    while from < to {
        let mid = from + (to - from) / 2;
        if xs[mid] < key {
            from = mid + 1;
        } else {
            to = mid;
        }
    }
    if from < xs.len() && xs[from] == key {
        return from;
    }
    xs.len()
}

pub fn search(xs: &[u64], keys: &[u64]) -> u64 {
    let mut total: u64 = 0;
    for &key in keys {
        total += find(xs, key) as u64;
    }
    total
}
