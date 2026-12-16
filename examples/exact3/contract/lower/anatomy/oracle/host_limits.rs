use contract_lower::tags;

fn check_hosts() -> usize {
    let mut seed = 0x1139_005au32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };
    // Three nested elements and a fill. The preorder node numbers
    // exclude the lists which separate the source handles 1, 3 and 5.
    let mut data = Vec::new();
    for i in 0..3 {
        data.extend([13,1,0,0,0,0,0]);
        data.extend([0,1,i,0,0,0,0]);
    }
    data.extend([13,1,0,0,0,0,0, 2,0,0,0,0,0,0]);
    let mut elements = [0;32];
    let mut text = Vec::new();
    let tags = ["svg", "text", "path", "feBlend", "svg\0", "SVG", "g", "box", "é",
        "linearGradient", "feFuncA", "tspan", "foreignObject", "filter", "use", "mask"];
    for i in 0..1_000_000 {
        text.clear();
        let mut want = [0;3];
        let mut valid = true;
        let mut inside = false;
        for (j, bit) in want.iter_mut().enumerate() {
            let start = text.len();
            if i<256 && j==1 {
                text.push(i as u8);
            } else if i==256 && j==2 {
                text.resize(start+65535,b'x');
            } else {
                text.extend_from_slice(tags[next() as usize%tags.len()].as_bytes());
                if next()%3==0 {
                    for _ in 0..next()%17 { text.push(next() as u8); }
                }
            }
            let p = 4*(2*j+1);
            elements[p] = start as u32;
            elements[p+1] = text.len() as u32;
            match std::str::from_utf8(&text[start..]) {
                Ok(t) => {
                    inside |= t=="svg";
                    *bit = u8::from(inside || is_svg(t));
                },
                Err(_) => valid=false,
            }
        }
        let mut dst = [9;3];
        let result = cl_ffi::cl_anatomy_slot_hosts(&data,&[],&text,&elements,&[1,3,5],
            &mut [0;8],&mut [0;20],&mut [0;4],&mut dst);
        assert_eq!(result,Ok(if valid {3} else {u32::MAX}),"{i} {text:?}");
        if valid { assert_eq!(dst,want,"{i} {text:?}"); }
    }
    1_000_000
}
