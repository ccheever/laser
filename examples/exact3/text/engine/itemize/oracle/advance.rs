for a in [i32::MIN, -65, 0, 1, i32::MAX] {
    for b in [i32::MIN, -1, 0, 64, i32::MAX] {
        let edge=InlineEdge {decoration:LayoutUnit::from_raw(a),margin:LayoutUnit::from_raw(b)};
        let bits=edge.advance().to_bits();
        emit(&[a as u32,b as u32,bits as u32,(bits>>32)as u32]);
    }
}
