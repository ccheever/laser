// Helpers for an example assembled from the test inputs in the scratch tree.
// All results come from the original Rust library, std and the test mirror.
fn source_has(key: &str, src: &str, needle: &str) -> bool {
    let present = src.contains(needle);
    println!("contains\t{key}\t{needle}\t{present}");
    present
}

fn source_lines(key: &str, src: &str) -> usize {
    let count = src.lines().count();
    println!("lines\t{key}\t{count}");
    count
}

fn unpack(packed: u32, color: u32) -> exact_android::fields::DecodedFieldHints {
    let h = exact_android::fields::unpack_traits(packed, color);
    let words = [
        packed,
        color,
        h.capitalization,
        h.keyboard,
        h.returnkey,
        h.content,
        h.correction_off as u32,
        h.spelling_off as u32,
        h.secure as u32,
        h.placeholder_coloured as u32,
        h.placeholder_color,
    ];
    println!("unpack\t{}", words.map(|w| w.to_string()).join(" "));
    h
}

fn refusal(delta: &[u8], error: &(dyn std::any::Any + Send)) {
    let reason = error.downcast_ref::<String>().unwrap();
    let raw: String = delta.iter().map(|x| format!("{x:02x}")).collect();
    println!("mirror\t{raw}\t{reason}");
}
