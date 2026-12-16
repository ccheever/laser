#[derive(Default)]
struct Walk {
    state: [u32; 1],
    words: Vec<u32>,
}
impl Walk {
    fn push(&mut self, id: u32, inert: bool) {
        loop {
            let need =
                k::ah_walk_append(&mut self.state, &mut self.words, &[id, inert as u32], 1, 1)
                    .unwrap();
            if need == 0 {
                break;
            }
            self.words.resize(u32::try_from(need).unwrap() as usize, 0);
        }
    }
    fn pop(&mut self) -> Option<(u32, bool)> {
        let bit = k::ah_walk_next(&mut self.state, &self.words)
            .unwrap()
            .checked_sub(1)?;
        let id = k::ah_walk_next(&mut self.state, &self.words)
            .unwrap()
            .checked_sub(1)
            .unwrap();
        Some((id.try_into().unwrap(), bit != 0))
    }
}
fn selected_gestures(
    snap: &Snapshot,
    whole: bool,
    rev: Option<&Revision>,
    nodes: &[(u32, u8)],
) -> (Vec<(u32, String)>, Vec<u32>) {
    let events = gesture_loan(snap, rev, nodes);
    let len = events.len() / 5;
    let mut marks = vec![0; len];
    assert!(k::ah_delta_gesture_plan(
        whole,
        &events,
        &mut vec![0; len],
        &mut vec![0; len],
        &mut marks
    )
    .unwrap());
    let mut publish = Vec::new();
    let mut remove = Vec::new();
    for (row, mark) in events.chunks_exact(5).zip(marks) {
        let id = row[0];
        match mark {
            0 => {}
            1 => publish.push((id, snap.row::<Gesture>(id).unwrap().1.clone())),
            2 => remove.push(id),
            _ => unreachable!(),
        }
    }
    (publish, remove)
}
