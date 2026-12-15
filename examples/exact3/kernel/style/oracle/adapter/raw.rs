fn path(index: u32) -> String {
    let mut dst = vec![0; 32];
    loop {
        let n = laser_style::ks_build_path(index, &mut dst).unwrap();
        if n == -1 {
            panic!("unknown build path");
        }
        if n < 0 {
            dst.resize((-2 - n) as usize, 0);
        } else {
            dst.truncate(n as usize);
            return String::from_utf8(dst).unwrap();
        }
    }
}
fn raw_generate(source: &[u8]) -> Option<Vec<u8>> {
    let size = u32::try_from(source.len()).unwrap();
    let cap = |i| usize::try_from(laser_style::ks_build_space(size, i).unwrap()).unwrap();
    let mut image = vec![0; cap(0)];
    let mut refs = vec![0; cap(1)];
    let mut rows = vec![0; cap(2)];
    let mut nums = vec![0; cap(3)];
    let mut colors = vec![0; cap(4)];
    let mut names = vec![0; cap(5)];
    let mut scratch = vec![0; cap(6)];
    let mut dst = vec![0; cap(7)];
    loop {
        let n = laser_style::ks_build_schema(
            source,
            &mut image,
            &mut refs,
            &mut rows,
            &mut nums,
            &mut colors,
            &mut names,
            &mut scratch,
            &mut dst,
        )
        .unwrap();
        match n {
            -1 => return None,
            n if n < 0 => dst.resize((-2 - n) as usize, 0),
            n if n >= 1 << 33 => scratch.resize((n as u32) as usize, 0),
            n if n >= 1 << 32 => panic!(
                "{}",
                std::str::from_utf8(&dst[..(n as u32) as usize]).unwrap()
            ),
            n => {
                dst.truncate(n as usize);
                return Some(dst);
            }
        }
    }
}
