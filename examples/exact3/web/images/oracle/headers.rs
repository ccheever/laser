fn emit(data: &[u8]) {
    let (w, h) = decode(data).unwrap_or_default();
    for b in data {
        print!("{b:02x}");
    }
    println!("\t{w}\t{h}");
}

fn main() {
    if let Some(header) = std::env::args().nth(1) {
        println!("ready");
        use std::io::Write;
        std::io::stdout().flush().unwrap();
        emit(header.as_bytes());
        return;
    }
    seeded_tx_img_dims_decoders();
    for size in [6, 7] {
        let data = [255, 216, 255, 192, 0, size, 8, 0, 2, 0, 3];
        emit(&data[..4 + size as usize]);
        emit(&data);
    }
    for s in [
        "<SVG /height=' 2 PX ' width=1>",
        "  <svg width=1 height=2>",
        "<svg width='1' height=2>",
        "<svg width=3 width=4 height=1>",
        "<svg width=0 width=1 height=2>",
        "<svg width=1 height=2 extra='>'>",
        "<svg width=1 height=2 extra='>",
        "<svg width=1 height=2",
        "<svg width=>",
        "<svg >",
        "<svg ",
        "<?foo",
        "<!--x",
        "<!x",
        "<!doctype><svg width=1 height=2>",
        "<div><svg width=1 height=2>",
        "<svgx width=1 height=2>",
        "<svg\x0bwidth=1 height=2>",
        "<svg\twidth=1\nheight=2>",
        "\u{feff}<svg height='3' width='1'/>",
        "<svg foo / width = \u{2003}1 height=2>",
    ] {
        emit(s.as_bytes());
    }
    for num in [
        "0",
        "65535",
        "65536",
        "1.000001",
        "1.00000101",
        "0.999999",
        "0.9999991",
        "1.0000009",
        "1.",
        "-.2",
        "+2",
        "2..0",
        "2px",
        "px",
        " 2  pX ",
        "",
        ".",
        "1e1",
        " 2\u{a0}",
        "２px",
    ] {
        emit(format!("<svg width='{num}' height='1'>").as_bytes());
        emit(format!("<svg width='1' height='{num}'>").as_bytes());
    }
    for i in 0..=255 {
        emit(&[255, 216, 255, i, 0, 7, 8, 1, 1, 1, 2]);
        emit(&[255, 216, 255, i, 255, 192, 0, 7, 8, 1, 2, 1, 1]);
    }
    for b in [
        minimal_png(65535, 65535),
        minimal_jpeg(192, 257, 600),
        minimal_webp_vp8(65535, 65535),
        minimal_webp_vp8l(16384, 16384),
        minimal_webp_vp8x(65535, 65535),
        minimal_webp_vp8x(65536, 1),
    ] {
        for end in 0..=b.len() {
            emit(&b[..end]);
        }
        for i in 0..b.len() {
            let mut m = b.clone();
            m[i] ^= 1;
            emit(&m);
        }
    }
    for n in [8191, 8192, 8193] {
        let mut b = vec![32; n];
        let tag = b"<svg width=1 height=2>";
        b[n - tag.len()..].copy_from_slice(tag);
        emit(&b);
    }
    emit(b"<svg width=1 height=2>\xff");
    emit(b"\xff<svg width=1 height=2>");
    for magic in [b"GIF87a", b"GIF89a", b"GIF88a"] {
        for (w, h) in [(0, 1), (1, 0), (1, 1), (65535, 65535)] {
            let b = minimal_gif(magic, w, h);
            for end in 0..=b.len() {
                emit(&b[..end]);
            }
        }
    }
}
