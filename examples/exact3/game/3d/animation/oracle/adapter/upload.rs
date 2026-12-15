use super::*;
use g3_native as k;

fn visible(instance: Option<&Instance>, view: ViewId) -> bool {
    let scope = instance.and_then(|s| s.scope);
    k::g3_animation_visible(
        instance.is_some(),
        scope.is_some(),
        scope.map_or(0, |id| id.0 as u64),
        view.0 as u64,
    )
    .unwrap()
}
pub(super) fn mark(view: &mut View, i: usize, instances: &[Option<Instance>]) {
    view.marked.resize(instances.len(), false);
    let n = view.dirty.len();
    view.dirty.push(0);
    let q = k::g3_animation_mark(
        i as u32,
        n as u32,
        view.marked[i],
        visible(instances[i].as_ref(), view.id),
        &mut view.dirty,
    )
    .unwrap();
    assert_eq!(q.status, 0);
    view.dirty.truncate(q.detail as usize);
    if q.completed != 0 {
        view.marked[i] = true;
    }
}
fn stage(p: &mut Palettes, slot: usize, model: usize, instance: Option<usize>) {
    let m = &p.models[model];
    let Some(record) = &m.record else { return };
    let rows = instance.map_or(&m.rest, |i| &p.instances[i].as_ref().unwrap().rows);
    p.words.clear();
    p.words.extend(
        rows.iter()
            .flat_map(|m| m.0.iter().flatten().map(|v| v.to_bits())),
    );
    let q = k::g3_palette_stage(
        slot as u32,
        p.draw_stride,
        record.view().node_count(),
        &m.nodes,
        &p.words,
        &mut p.staged,
    )
    .unwrap();
    assert_eq!(q.status, 0);
    let (a, b) = p.runs.last().copied().unwrap_or_default();
    let r = k::g3_palette_run(!p.runs.is_empty(), a, b, q.completed, q.remaining).unwrap();
    assert_eq!(r.status, 0);
    match r.detail {
        0 => (),
        1 => p.runs.push((r.completed, r.remaining)),
        2 => *p.runs.last_mut().unwrap() = (r.completed, r.remaining),
        _ => unreachable!(),
    }
}
pub(super) fn frame(p: &mut Palettes, at: &FrameAt, out: &mut FrameData<'_>) {
    let time = (at.tick, at.phase);
    let n = p.view_index(at.view);
    if n == p.views.len() {
        p.views.push(View {
            id: at.view,
            dirty: Vec::new(),
            marked: vec![],
            weights: 0,
            drawn: vec![],
        });
    }
    let request =
        k::g3_animation_frame(out.fresh(), p.views[n].weights, p.weight_revision).unwrap();
    let fresh = request.detail & 1 != 0;
    p.views[n].weights = request.completed;
    if fresh {
        for i in 0..p.instances.len() {
            mark(&mut p.views[n], i, &p.instances);
        }
    }
    for at_playing in (0..p.playing.0.len()).rev() {
        let i = p.playing.0[at_playing] as usize;
        if visible(p.instances[i].as_ref(), at.view) {
            p.evaluate(i, time);
        }
    }
    let mut pending = std::mem::take(&mut p.views[n].dirty);
    p.runs.clear();
    p.views[n].drawn.resize(p.instances.len(), None);
    for slot in pending.drain(..) {
        let i = slot as usize;
        if !visible(p.instances[i].as_ref(), at.view) {
            p.views[n].marked[i] = false;
            continue;
        }
        p.evaluate(i, time);
        p.views[n].marked[i] = false;
        let current = p.instances[i].as_ref().unwrap();
        let key = (current.revision, current.sampled.map_or(0, |s| s.1));
        let old = p.views[n].drawn[i];
        let (rev, phase) = old.unwrap_or_default();
        let write = k::g3_animation_write(fresh, old.is_some(), rev, key.0, phase, key.1).unwrap();
        p.views[n].drawn[i] = Some(key);
        if write {
            stage(p, i, current.model, Some(i));
        }
    }
    p.views[n].dirty = pending;
    if request.detail & 2 != 0 {
        for j in 0..p.models.len() {
            stage(p, p.capacity as usize + j, j, None);
        }
        let q = k::g3_palette_write(true, 0, p.weights.len() as u64).unwrap();
        out.write(13, q.offset, &p.weights[..q.bytes as usize]);
        #[cfg(debug_assertions)]
        {
            p.work.bytes = k::g3_animation_work(0, p.work.bytes, q.bytes, 0, true, true, false)
                .unwrap()
                .remaining;
        }
        p.views[n].weights = request.remaining;
    }
    for &(a, b) in &p.runs {
        let q = k::g3_palette_write(false, a, b).unwrap();
        out.write(
            12,
            q.offset,
            &p.staged[q.offset as usize..(q.offset + q.bytes) as usize],
        );
        #[cfg(debug_assertions)]
        {
            let w =
                k::g3_animation_work(p.work.written, p.work.bytes, q.bytes, 0, true, false, false)
                    .unwrap();
            p.work.written = w.completed;
            p.work.bytes = w.remaining;
        }
    }
}
