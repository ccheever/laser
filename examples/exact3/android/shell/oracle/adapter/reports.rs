fn reply(env: &mut Env<'_>, insets: bool, refusal: u32) -> Result<()> {
    let mut buf = [0; 160];
    let n = ash::ash_view_reason(insets, refusal, &mut buf).unwrap();
    if n == 0 {
        return Ok(());
    }
    let reason = std::str::from_utf8(&buf[..n as usize]).unwrap();
    let reason = jni::strings::JNIString::from(reason);
    env.throw((jni_str!("java/lang/IllegalStateException"), &*reason))
}

fn read_sides(env: &mut Env<'_>, rects: [JObject<'_>; 4]) -> Result<[[i32; 4]; 4]> {
    let names = [
        jni_str!("left"),
        jni_str!("top"),
        jni_str!("right"),
        jni_str!("bottom"),
    ];
    let mut values = [[0; 4]; 4];
    let mut failure = None;
    for step in 0.. {
        match ash::ash_view_step(true, step, failure.is_none()).unwrap() {
            0 => return Err(failure.unwrap()),
            17 => return Ok(values),
            request => {
                let i = (request - 1) as usize;
                match env
                    .get_field(&rects[i / 4], names[i % 4], jni_sig!("I"))
                    .and_then(|v| v.i())
                {
                    Ok(v) => values[i / 4][i % 4] = v,
                    Err(e) => failure = Some(e),
                }
            }
        }
    }
    unreachable!()
}
