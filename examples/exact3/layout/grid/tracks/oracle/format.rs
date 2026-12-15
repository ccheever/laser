// Field transport shared by the tracing build and the K adapter.
fn calc_data(table: &CalcTable) -> (Vec<u32>, bool) {
    let (entries, flag) = table.gd_data();
    let count = u32::try_from(entries.len()).expect("calc table exhausted");
    let words = count.checked_mul(7).expect("calc word count exhausted");
    let mut data = Vec::with_capacity(words as usize);
    for e in entries {
        for v in [e.px, e.fraction] {
            let b = v.to_bits();
            data.extend([b as u32, (b >> 32) as u32]);
        }
        data.extend(e.percent.gd_words());
    }
    (data, flag)
}

fn length_words(v: LengthValue) -> [u32; 5] {
    use LengthValue::*;
    match v {
        Auto => [0; 5],
        Px(x) => [1, x.to_bits(), 0, 0, 0],
        Percent(x) => [2, x.to_bits(), 0, 0, 0],
        AuthoredPercent(p) => {
            let [a, b, c] = p.gd_words();
            [3, 0, a, b, c]
        }
        Calc(id) => [4, id.0, 0, 0, 0],
        Keyword(k) => [5, k as u32, 0, 0, 0],
    }
}

fn spec_words(t: &GridTrackSize) -> [u32; 12] {
    use GridTrackSize::*;
    let mut w = [0; 12];
    w[0] = match t {
        Auto => 0,
        MinContent => 1,
        MaxContent => 2,
        Length(v) => {
            w[2..7].copy_from_slice(&length_words(*v));
            3
        }
        Fr(v) => {
            w[1] = v.to_bits();
            4
        }
        MinMax(_) => 5,
        FitContent(v) => {
            w[2..7].copy_from_slice(&length_words(*v));
            6
        }
        MinLength(v) => {
            w[2..7].copy_from_slice(&length_words(v[0]));
            w[7..].copy_from_slice(&length_words(v[1]));
            7
        }
    };
    w
}
