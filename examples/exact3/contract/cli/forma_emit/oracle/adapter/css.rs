use crate::fe::{ffi, packet, text};

fn importance(raw: &str) -> (String, bool) {
    let result = text(ffi::cli_fe_importance, raw.as_bytes());
    (result[1..].into(), result.starts_with('1'))
}

fn scope(context: &[String]) -> Result<(bool, u8), String> {
    let data = packet(
        0,
        0,
        &context.iter().map(String::as_str).collect::<Vec<_>>(),
    );
    let result = text(ffi::cli_fe_scope, &data);
    if result.starts_with('E') {
        return Err(result[1..].into());
    }
    Ok((result.starts_with('1'), result.as_bytes()[1] - b'0'))
}

fn value(raw: &str) -> Result<(String, Option<&'static str>), String> {
    let result = text(ffi::cli_fe_css_value, raw.as_bytes());
    if result.starts_with('E') {
        return Err(result[1..].into());
    }
    Ok((
        result[1..].into(),
        result
            .starts_with('1')
            .then_some("its fallback dropped: a token is never undefined"),
    ))
}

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
