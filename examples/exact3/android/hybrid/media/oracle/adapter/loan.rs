#[cfg(exact_vectors)]
use exact_scene::VectorPaint;
use exact_scene::{ColourScope, Kind, Revision, Snapshot, Table, Transform, VideoMedia};

pub fn loan(
    tag: u32,
    whole: bool,
    rev: Option<&Revision>,
    s: &Snapshot,
    entries: &[(u32, u8)],
    dark: bool,
    ignore: bool,
    live: &Live,
) -> (Vec<u32>, Vec<u8>, Vec<u32>) {
    let (kind, table) = match tag {
        1 => (Kind::Video as u32, Table::VideoMedia),
        #[cfg(exact_vectors)]
        2 => (Kind::Svg as u32, Table::VectorPaint),
        3 => (0, Table::Transform),
        _ => unreachable!("media tag unavailable in this build"),
    };
    let mut changed = Vec::new();
    let mut removed = Vec::new();
    if let Some(r) = rev {
        match tag {
            1 => changed.extend(r.videos.iter().map(|x| x.node)),
            #[cfg(exact_vectors)]
            2 => changed.extend(r.vectors.iter().map(|x| x.node)),
            _ => changed.extend(r.transforms.iter().map(|x| x.node)),
        }
        removed.extend(r.removals.iter().map(|x| [x.table, x.key as u32]));
    }
    // Project all keyed loans onto one index. Keep repeated inputs and
    // original order in each event stream.
    let mut ids = Vec::new();
    ids.extend(changed.iter().copied());
    ids.extend(removed.iter().map(|r| r[1]));
    ids.extend(entries.iter().map(|e| e.0));
    #[cfg(exact_vectors)]
    if tag == 2 {
        ids.extend(s.all_reading_order());
        ids.extend(s.rows::<VectorPaint>().keys().map(|x| *x as u32));
    }
    let (ids, live) = node_index(live, &ids);
    let mut x = vec![
        whole as u32,
        dark as u32,
        ignore as u32,
        kind,
        table as u32,
        Table::Node as u32,
        ids.len() as u32,
        live.len() as u32,
        changed.len() as u32,
        removed.len() as u32,
        entries.len() as u32,
        0,
    ];
    let mut edges = Vec::<u32>::new();
    let mut src = Vec::new();
    for &id in &ids {
        let mut r = [0; 18];
        r[0] = id;
        if let Some(item) = s.item(id) {
            r[1] = item.node.kind;
            #[cfg(exact_vectors)]
            if tag == 2 {
                r[5] = edges.len() as u32;
                r[6] = item.children.len() as u32;
                edges.extend(item.children.iter().copied());
            }
        }
        match tag {
            1 => {
                if let Some((v, text)) = s.row::<VideoMedia>(id) {
                    r[7] = 1;
                    r[8..12].copy_from_slice(&[
                        v.flags,
                        v.fit,
                        src.len() as u32,
                        text.len() as u32,
                    ]);
                    src.extend(text.as_bytes());
                }
            }
            #[cfg(exact_vectors)]
            2 => {
                if let Some(parent) = s.parent(id) {
                    r[2] = 1;
                    r[3] = parent;
                }
                #[cfg(all(exact_native, exact_scene_admission))]
                if let Some((v, _)) = s.row::<ColourScope>(id) {
                    r[4] = v.scheme;
                }
                if let Some((v, _)) = s.row::<VectorPaint>(id) {
                    r[7] = 1;
                    r[8..].copy_from_slice(&[
                        v.site,
                        v.fill,
                        v.stroke,
                        v.current,
                        v.fill_light,
                        v.fill_dark,
                        v.stroke_light,
                        v.stroke_dark,
                        v.light,
                        v.dark,
                    ]);
                }
            }
            _ => {
                if let Some((v, _)) = s.row::<Transform>(id) {
                    r[7] = 1;
                    r[8..15].copy_from_slice(
                        &[v.tx, v.ty, v.tx_pct, v.ty_pct, v.tz, v.angle, v.axis_z]
                            .map(f32::to_bits),
                    );
                }
            }
        }
        x.extend(r);
    }
    x[11] = edges.len() as u32;
    x.extend(live);
    x.extend(changed);
    x.extend(removed.into_iter().flatten());
    x.extend(entries.iter().flat_map(|&(id, m)| [id, m as u32]));
    x.extend(edges);
    // Return the ordered K index unchanged for publication.
    (x, src, ids)
}

// Wide byte loans. The decoder owns the offset and continuation. The
// backing store is private to this call until K signals completion.
pub fn paged<E: std::fmt::Debug>(
    tag: u32,
    s: &[u8],
    step: impl Fn(u32, u64, &[u8], &mut [u64], &mut [u32]) -> Result<u32, E>,
) -> Option<Vec<u32>> {
    let mut state = [0; 6];
    let mut words = Vec::new();
    let mut page = [0; 4096];
    loop {
        let start = state[0] as usize;
        let end = s.len().min(start.saturating_add(16384));
        let n = step(tag, s.len() as u64, &s[start..end], &mut state, &mut page).unwrap();
        if n == u32::MAX {
            return None;
        }
        words.extend_from_slice(&page[..n as usize]);
        if state[1] == 6 {
            if tag != 4 {
                words[2] = state[5] as u32;
            }
            return Some(words);
        }
    }
}
