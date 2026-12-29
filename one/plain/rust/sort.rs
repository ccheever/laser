pub fn sort(xs: &mut [u32]) {
    if xs.len() < 2 {
        return;
    }
    let pivot = xs[xs.len() / 2];
    let mut i = 0;
    let mut j = xs.len();
    while i < j {
        while xs[i] < pivot {
            i += 1;
        }
        while xs[j - 1] > pivot {
            j -= 1;
        }
        if i < j {
            xs.swap(i, j - 1);
            i += 1;
            j -= 1;
        }
    }
    sort(&mut xs[..j]);
    sort(&mut xs[i..]);
}
