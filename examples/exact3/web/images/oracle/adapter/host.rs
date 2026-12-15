extern crate image_k;
fn image_name(s: &str) -> &str {
    let span = image_k::web_images_name(s.as_bytes()).unwrap();
    let start = (span >> 32) as usize;
    &s[start..][..span as u32 as usize]
}
fn image_call(entry: &str) {
    use std::io::Write;
    if let Some(path) = std::env::var_os("IMAGE_TRACE") {
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)
            .unwrap();
        let line = format!(
            "{}\t{}\n",
            std::thread::current().name().unwrap_or("-"),
            entry
        );
        f.write_all(line.as_bytes()).unwrap();
    }
}

extern crate image_plan;
fn image_literal(p: &exact_plan::Plan, body: &[u8]) -> bool {
    let rows = p
        .derives
        .iter()
        .flat_map(|d| {
            [
                d.body.offset,
                d.body.len,
                d.owner.map_or(u32::MAX, |a| a.0),
                d.unsettled as u32,
                d.ty.0,
            ]
        })
        .collect::<Vec<_>>();
    match image_plan::plan_is_literal(&rows, &p.code, body).unwrap() {
        0 => true,
        15 => false,
        _ => panic!("invalid literal walk"),
    }
}

fn image_instructions(
    code: &[u8],
) -> impl Iterator<Item = Result<exact_plan::bytecode::Instruction, ()>> + '_ {
    let mut cursor = [0; 2];
    std::iter::from_fn(move || {
        let mut w = [0; 6];
        match image_plan::plan_code_iter(code, &mut cursor, &mut w).unwrap() {
            0 => None,
            1 => Some(Ok(exact_plan::bytecode::Instruction {
                pc: w[0] as usize,
                op: exact_plan::Opcode::from_wire(w[1] as u8).unwrap(),
                args: [w[2], w[3], w[4]],
                number: f64::from_bits(w[5]),
            })),
            _ => Some(Err(())),
        }
    })
}
