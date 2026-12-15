mod restoration {
    use super::k;
    include!("restore.rs");
}

fn restore_cases(count: u32) -> u32 {
    let mut seed = 0x910e_d819_32a5_f69bu64;
    let roles = restoration::role_bytes();
    let mut completed = 0;
    for i in 0..count {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let key = format!("name.x{:x}", seed >> 32);
        let other = format!("other.x{:x}", seed as u32);
        let colour = format!("#{:06x}", seed & 0xffffff);
        let body = match i % 10 {
            0 => format!("dials\n  {key}: color = {colour}"),
            1 => format!("dials\n  {key}: length = {} in 0..255", seed % 256),
            2 => format!("theme\n  {key}: color = {colour}\n  {other} = 3"),
            3 => format!("theme\n  {key} = {colour}\n  {key} = inherit"),
            4 => format!("dials\n  {key}: color = inherit\ntheme\n  {key} = {colour}"),
            5 => format!("theme\n  {key} ="),
            6 => format!("theme\n  {other} = 2\n  {key} = {colour}  scheme=fixed"),
            7 => format!("theme\n  {key} = \"é🌳{}\"", char::from((seed >> 16) as u8)),
            8 => format!("theme\n  {key} = {colour} // 🌳"),
            _ => format!("theme\n  {key} = {colour}"),
        };
        let mut design = format!("forma sample\n{body}\n");
        match (seed >> 8) % 13 {
            0 => design = design.replace('\n', "\r\n"),
            1 => {
                let pos = seed as usize % design.len();
                if design.is_char_boundary(pos) {
                    design.truncate(pos);
                }
            }
            2 => {
                let pos = seed as usize % design.len();
                if design.is_char_boundary(pos) {
                    design.insert(pos, char::from((seed >> 24) as u8));
                }
            }
            _ => {}
        }
        let name = match (seed >> 19) % 6 {
            0 => format!("dial:{key}"),
            1 => format!("token:{key}"),
            2 => other,
            _ => key,
        };
        let expected = exact_session::edit::restored_token_value(&design, &name);
        let actual = restoration::restore(&design, &name, &roles);
        assert_eq!(actual, expected, "restore {i} {name:?} {design:?}");
        completed += 1;
    }
    completed
}
