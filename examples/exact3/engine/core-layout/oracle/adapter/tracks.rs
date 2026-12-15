fn encode_breadth(b: Breadth) -> [u32; 2] {
    use Breadth::*;
    match b {
        Auto => [0, 0],
        MinContent => [1, 0],
        MaxContent => [2, 0],
        Px(x) => [3, x.to_bits()],
        Rem(x) => [4, x.to_bits()],
        Percent(x) => [5, x as u32],
        Fr(x) => [6, x.to_bits()],
        FitPx(x) => [7, x.to_bits()],
        FitRem(x) => [8, x.to_bits()],
        FitPercent(x) => [9, x as u32],
    }
}

pub fn encode(tracks: &[Track]) -> Vec<u32> {
    let mut words = Vec::with_capacity(5 * tracks.len());
    for &track in tracks {
        let (tag, a, b) = match track {
            Track::Size(a) => (0, a, None),
            Track::MinMax(a, b) => (1, a, Some(b)),
            Track::AutoFill(a, b) => (2, a, b),
            Track::AutoFit(a, b) => (3, a, b),
        };
        words.push(tag);
        words.extend(encode_breadth(a));
        words.extend(b.map_or([10, 0], encode_breadth));
    }
    words
}

fn decode(words: &[u32]) -> GridTrackSize {
    use GridTrackSize::*;
    let length = || match words[1] {
        1 => LengthValue::Px(f32::from_bits(words[2])),
        3 => LengthValue::AuthoredPercent(AuthoredPercentage::from_basis_points(words[2] as i32)),
        _ => unreachable!(),
    };
    match words[0] {
        0 => Auto,
        1 => MinContent,
        2 => MaxContent,
        3 => Length(length()),
        4 => Fr(f32::from_bits(words[2])),
        6 => FitContent(length()),
        _ => unreachable!(),
    }
}

pub fn k_tracks(tracks: &[Track], rem: f32) -> (Vec<GridTrackSize>, Option<GridAutoRepeat>) {
    let mut dst = vec![0; 3 + 7 * tracks.len()];
    assert_eq!(
        cl_abi::cl_resolve_tracks(&encode(tracks), rem.to_bits(), &mut dst),
        Ok(0)
    );
    decode_tracks(dst)
}

fn decode_tracks(dst: Vec<u32>) -> (Vec<GridTrackSize>, Option<GridAutoRepeat>) {
    let mut rows = dst[3..].chunks_exact(7).map(|s| {
        let a = decode(&s[1..4]);
        if s[0] == 0 {
            a
        } else {
            GridTrackSize::MinMax(Box::new((a, decode(&s[4..]))))
        }
    });
    let fixed = rows.by_ref().take(dst[0] as usize).collect();
    let auto = (dst[2] != 0).then(|| GridAutoRepeat {
        at: dst[1] as usize,
        fit: dst[2] == 3,
        tracks: rows.collect(),
    });
    (fixed, auto)
}
