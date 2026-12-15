fn svg(text: &str, d: &mut PathData) {
    let mut bytes = vec![0; 128];
    let mut state = [0; 12];
    let mut cursor = [0.; 4];
    loop {
        let n = port_canvas::ffi::canvas_path_string(
            text.as_bytes(),
            &mut bytes,
            &mut state,
            &mut cursor,
        )
        .unwrap();
        if n != 0 {
            bytes.truncate(n as usize);
            break;
        }
        bytes.resize(bytes.len() * 2, 0);
    }
    d.outline = Outline(state);
    let [x, y, u, v] = cursor;
    d.subpath = (bytes.len() > 8).then_some(((x, y), (u, v)));
    for r in crate::list::records(&bytes).unwrap() {
        d.segs.push(match r.op {
            Op::MoveTo => PathSeg::Move(r.at(0), r.at(1)),
            Op::LineTo => PathSeg::Line(r.at(0), r.at(1)),
            Op::QuadTo => PathSeg::Quad(r.at(0), r.at(1), r.at(2), r.at(3)),
            Op::CubicTo => PathSeg::Cubic(r.at(0), r.at(1), r.at(2), r.at(3), r.at(4), r.at(5)),
            Op::ClosePath => PathSeg::Close,
            _ => unreachable!(),
        });
    }
}
