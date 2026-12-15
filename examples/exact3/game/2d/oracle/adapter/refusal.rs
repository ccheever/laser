fn directory(name: &str) -> u32 {
    match name {
        "picture_wait" => 0,
        "particle_rate" => 1,
        "particle" => 2,
        "atlas_size" => 3,
        "atlas_grid" => 4,
        "cell" => 5,
        "region" => 6,
        "alpha" => 7,
        "circle" => 8,
        "ring" => 9,
        "arc" => 10,
        "box_corner" => 11,
        "line" => 12,
        "capsule" => 13,
        "outline" => 14,
        "number" => 15,
        "order_y" => 16,
        "text_length" => 17,
        "text_size" => 18,
        "text_gap" => 19,
        "text_set" => 20,
        "glyph_image" => 21,
        "glyph_lines" => 22,
        "glyph_duplicate" => 23,
        "glyph_cell" => 24,
        "glyph_advance" => 25,
        "glyph_offset" => 26,
        "glyph_kerning" => 27,
        "glyph_replacement" => 28,
        "glyph_set_id" => 29,
        "pixel_art_twice" => 30,
        "parallax" => 31,
        "parallax_twice" => 32,
        "glyph_set_builtin" => 33,
        "glyph_image_limit" => 34,
        "glyph_atlas_limit" => 35,
        "layers" => 36,
        "layer" => 37,
        _ => unreachable!(),
    }
}
#[cfg(any(
    exact_delivery_refusals,
    exact_2d_delivery_refusals,
    all(target_arch = "wasm32", not(debug_assertions))
))]
fn deliver(name: &str, args: Vec<Argument>) -> ! {
    let id = directory(name);
    let raw: Vec<_> = args
        .iter()
        .enumerate()
        .map(|(i, a)| match a {
            Argument::Unsigned(x) => *x,
            Argument::Signed(x) => *x as u64,
            Argument::Float(x) => u64::from(*x),
            Argument::Text(_) => i as u64,
            _ => unreachable!(),
        })
        .collect();
    let mut result = [0; 12];
    let code = match crate::g2::g2_refuse(id, &raw, &mut result).unwrap() {
        217 => "E0217",
        851 => "E0851",
        850 => "E0850",
        200 => "E0200",
        201 => "E0201",
        202 => "E0202",
        203 => "E0203",
        204 => "E0204",
        205 => "E0205",
        206 => "E0206",
        207 => "E0207",
        208 => "E0208",
        209 => "E0209",
        210 => "E0210",
        211 => "E0211",
        212 => "E0212",
        213 => "E0213",
        280 => "E0280",
        281 => "E0281",
        282 => "E0282",
        283 => "E0283",
        284 => "E0284",
        285 => "E0285",
        286 => "E0286",
        287 => "E0287",
        288 => "E0288",
        289 => "E0289",
        290 => "E0290",
        291 => "E0291",
        292 => "E0292",
        293 => "E0293",
        294 => "E0294",
        295 => "E0295",
        296 => "E0296",
        297 => "E0297",
        298 => "E0298",
        299 => "E0299",
        279 => "E0279",
        _ => unreachable!(),
    };
    let values = result[..args.len() * 2]
        .chunks_exact(2)
        .map(|r| match r[0] {
            1 => Argument::Unsigned(r[1]),
            2 => Argument::Signed(r[1] as i64),
            3 => Argument::Float(r[1] as u32),
            4 => args[r[1] as usize].clone(),
            _ => unreachable!(),
        })
        .collect();
    raise(code, values)
}

#[cfg(not(any(
    exact_delivery_refusals,
    exact_2d_delivery_refusals,
    all(target_arch = "wasm32", not(debug_assertions))
)))]
fn sentence(name: &str, args: Vec<Argument>) -> ! {
    let mut text = Vec::new();
    let raw: Vec<_> = args
        .into_iter()
        .map(|a| match a {
            Argument::Unsigned(n) => n,
            Argument::Signed(n) => n as u64,
            Argument::Float(n) => n.into(),
            Argument::Text(s) => {
                let at = u32::try_from(text.len()).expect("text offset exceeds u32");
                text.extend_from_slice(s.as_bytes());
                u64::from(u32::try_from(s.len()).expect("text length exceeds u32")) << 32 | u64::from(at)
            }
            _ => unreachable!(),
        })
        .collect();
    let id = directory(name);
    let n = crate::g2::g2_message(id, &raw, &text, &mut []).unwrap();
    assert_ne!(n, u32::MAX);
    let mut bytes = vec![0; n as usize];
    assert_eq!(
        crate::g2::g2_message(id, &raw, &text, &mut bytes).unwrap(),
        n
    );
    panic!("{}", String::from_utf8(bytes).unwrap())
}
