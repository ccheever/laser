use crate::types::{LookSnapshot, OwnerActionability};
use exact_game_core::Owner;

fn key(buf: &mut Vec<u8>, owner: Option<&Owner>) {
    match owner {
        None => buf.extend(0u32.to_le_bytes()),
        Some(Owner::Entity(e)) => {
            buf.extend(9u32.to_le_bytes());
            buf.push(0);
            buf.extend(e.index.to_le_bytes());
            buf.extend(e.generation.to_le_bytes());
        }
        Some(Owner::Instance { scope, key }) => {
            buf.extend(u32::try_from(9 + key.len()).unwrap().to_le_bytes());
            buf.push(1);
            buf.extend(scope.0.to_le_bytes());
            buf.extend(scope.1.to_le_bytes());
            buf.extend(&**key);
        }
    }
}

pub fn pack(snap: &LookSnapshot, cap: usize, target: Option<&Owner>) -> Vec<u8> {
    let mut buf = Vec::new();
    for x in snap.view_size_px {
        buf.extend(x.to_le_bytes());
    }
    buf.extend(u32::try_from(cap).unwrap_or(u32::MAX).to_le_bytes());
    key(&mut buf, target);
    for s in &snap.seen {
        key(&mut buf, Some(&s.owner));
        buf.push(
            s.visible_pixels.is_some() as u8
                | ((s.visible_pixels.unwrap_or(0) > 0) as u8) << 1
                | (s.visible_point_px.is_some() as u8) << 2
                | (s.overlay as u8) << 3,
        );
        for x in s
            .rect_px
            .into_iter()
            .chain(s.visible_point_px.unwrap_or_default())
        {
            buf.extend(x.to_le_bytes());
        }
        buf.extend(u32::try_from(s.occluded_by.len()).unwrap().to_le_bytes());
    }
    buf
}

#[cfg(not(stock))]
fn unpack(snap: &LookSnapshot, cap: usize, target: Option<&Owner>) -> (Vec<OwnerActionability>, bool) {
    let covers: Vec<_> = snap.seen.iter().flat_map(|x| &x.occluded_by).collect();
    let mut buf = vec![0; 1 + 9 * snap.seen.len() + covers.len()];
    let n = pt::pt_owners(&pack(snap, cap, target), cfg!(target_arch = "aarch64"), &mut buf).unwrap() as usize;
    let mut rows = Vec::new();
    let mut p = 1;
    while p < n {
        let v = &buf[p..];
        let f = |i: usize| f32::from_bits(v[i]);
        let k = v[8] as usize;
        rows.push(OwnerActionability {
            owner: snap.seen[v[0] as usize].owner.clone(),
            rect_px: [f(2), f(3), f(4), f(5)],
            actionable: v[1] & 1 != 0,
            action_point_px: (v[1] & 1 != 0).then(|| [f(6), f(7)]),
            occlusion_checked: v[1] & 2 != 0,
            occluded: v[1] & 4 != 0,
            occluded_by: v[9..9 + k].iter().map(|&j| covers[j as usize].clone()).collect(),
        });
        p += 9 + k;
    }
    assert_eq!(p, n);
    (rows, buf[0] != 0)
}

#[cfg(not(stock))]
pub(crate) fn resolve_owner_actionability(
    snap: &LookSnapshot,
    target: &Owner,
) -> Option<OwnerActionability> {
    unpack(snap, 1, Some(target)).0.pop()
}

#[cfg(not(stock))]
pub(crate) fn group_owner_actionability(
    snap: &LookSnapshot,
    cap: usize,
) -> (Vec<OwnerActionability>, bool) {
    unpack(snap, cap, None)
}
