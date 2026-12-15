include!("timed.rs");

fn literal(bytes: &[u8]) -> String {
    format!(
        "b\"{}\"",
        bytes
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>()
    )
}

fn single(t: &Track<f32>) -> String {
    format!(
        "gc_motion_project(start: {},ticks: {},bits: {})",
        t.start.0,
        t.ticks,
        t.phase.bits()
    )
}
fn record_single(name: &str, t: &Track<f32>) {
    println!("\tlet {name}={}", single(t));
    println!(
        "\tif {name}.finite!={} or {name}.tick!={}: return false",
        t.deadline().is_some(),
        t.ends().0
    );
}
fn record_pair(name: &str, t: &Timed) {
    println!(
        "\tlet {name}=gc_motion_pair(a: {},b: {})",
        single(&t.alpha),
        single(&t.scale)
    );
    println!(
        "\tif {name}.finite!={} or {name}.tick!={}: return false",
        t.until().is_some(),
        t.until().map_or(0, |t| t.0)
    );
}
fn main() {
    println!("pub fn test_gc_track_deadline() -> bool:");
    first();
    second();
    println!(
        "\treturn gc_motion_view_until(have: false,latest: 0,present: {},end: 0)==false",
        Still.until().is_some()
    );
    println!("pub fn test_gc_curve_data() -> bool:");
    for curve in [
        Curve::Linear,
        Curve::EaseIn,
        Curve::EaseOut,
        Curve::EaseInOut,
        Curve::Step,
    ] {
        let bytes = data::encode(&curve);
        let tag = u32::from_le_bytes(bytes.try_into().unwrap());
        println!("\tif gc_motion_test_tag(GcCurve.{curve:?})!={tag}: return false");
    }
    let track = Track {
        value: 2.0f32,
        target: 6.,
        start: Tick(10),
        phase: Phase::ZERO,
        ticks: 4,
        curve: Curve::EaseOut,
    };
    let mut bytes = data::Writer::new();
    bytes.f32(track.value);
    bytes.f32(track.target);
    Data::encode(&track.start, &mut bytes);
    bytes.u32(track.ticks);
    bytes.u8(track.curve as u8);
    println!("\tlet data={}", literal(bytes.as_bytes()));
    println!("\tif data.len!=21 or data.read_u32_le(0)!=f32_to_bits(f64_to_f32(2.0)) or data.read_u32_le(4)!=f32_to_bits(f64_to_f32(6.0)): return false");
    println!("\treturn data.read_u32_le(8)==10 and data.read_u32_le(12)==0 and data.read_u32_le(16)==4 and as_u32(data[20])==gc_motion_test_tag(GcCurve.EaseOut)");
    println!("pub fn test_gc_field_admission() -> bool:");
    for row in [
        vec![f32::NAN],
        vec![f32::NAN, 0.],
        vec![0., f32::INFINITY, 0.],
        vec![0., 0., f32::NEG_INFINITY, 0.],
        vec![f32::NAN, 0., 0., 1.],
        vec![0., -0., f32::MAX, 1.],
    ] {
        let bytes = row.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
        println!(
            "\tif gc_motion_test_fields({})!={}: return false",
            literal(&bytes),
            row.iter().all(|v| TrackValue::is_finite(*v))
        );
    }
    println!("\treturn true");
}
