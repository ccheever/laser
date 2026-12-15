fn video_columns(set: &dyn exact_core::scene_delta::columns::Set) -> u32 {
    use exact_core::scene_delta::columns::Value;
    use exact_core_plan::vocab::PropId::*;
    let mut word = 0;
    for (i, id) in [Paused, Autoplay, Loop, Muted, Playsinline, Controls]
        .into_iter()
        .enumerate()
    {
        if let Some(Value::Bool(b)) = set.get(id as u16) {
            word |= (1 + u32::from(*b)) << (2 * i);
        }
    }
    word
}
