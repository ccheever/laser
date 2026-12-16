struct CommitRow<'a> {
    tag: u32,
    values: [f64; 6],
    strings: [&'a str; 4],
    has_before: bool,
}
impl<'a> CommitRow<'a> {
    fn new(value: &'a GestureCommitKind) -> Self {
        use GestureCommitKind::*;
        let mut values = [0.; 6];
        let mut strings = [""; 4];
        let mut has_before = false;
        let tag = match value {
            SwipeRight => 0,
            SwipeLeft => 1,
            DetentRelease { target, velocity } => {
                values[..2].copy_from_slice(&[*target, *velocity]);
                2
            }
            HeightRelease { height, velocity } => {
                values[..2].copy_from_slice(&[*height, *velocity]);
                3
            }
            TransformRelease {
                x,
                y,
                scale,
                vx,
                vy,
                vscale,
            } => {
                values = [*x, *y, *scale, *vx, *vy, *vscale];
                4
            }
            DoubleTap => 5,
            LongPress => 6,
            PanRelease { vx, vy } => {
                values[..2].copy_from_slice(&[*vx, *vy]);
                7
            }
            ReorderDrop(d) => {
                strings = [
                    &d.item_key,
                    d.before_key.as_deref().unwrap_or_default(),
                    &d.from_list_id,
                    &d.to_list_id,
                ];
                has_before = d.before_key.is_some();
                8
            }
        };
        Self {
            tag,
            values,
            strings,
            has_before,
        }
    }
}
