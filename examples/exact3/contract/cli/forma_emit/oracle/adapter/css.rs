use crate::fe::{ffi, packet, text};

fn without_block(design: &str, start: &str) -> Result<(String, Option<usize>), String> {
    let data = packet(0, 0, &[design, start]);
    let result = text(ffi::cli_fe_without, &data);
    if let Some(reason) = result.strip_prefix('E') {
        return Err(reason.into());
    }
    let (index, body) = result.split_once('\n').unwrap();
    let at = (index != "N").then(|| index.parse().unwrap());
    Ok((body.into(), at))
}

fn render(base: &str, at: Option<usize>, start: &str, tokens: &[Token]) -> (String, usize) {
    let result = text(
        ffi::cli_fe_render_css,
        &block_packet(base, at, start, tokens),
    );
    let (line, body) = result.split_once('\n').unwrap();
    (body.into(), line.parse().unwrap())
}
