fn delta_channels(snap: &Snapshot, id: u32, dark: bool) -> Vec<u32> {
    let mut loan = vec![dark as u32];
    if let Some((p, _)) = snap.row::<Paint>(id) {
        loan.extend([
            p.background_light,
            p.background_dark,
            p.top.to_bits(),
            p.right.to_bits(),
            p.bottom.to_bits(),
            p.left.to_bits(),
            p.top_light,
            p.top_dark,
            p.right_light,
            p.right_dark,
            p.bottom_light,
            p.bottom_dark,
            p.left_light,
            p.left_dark,
            p.top_left_x.to_bits(),
            p.top_right_x.to_bits(),
            p.bottom_right_x.to_bits(),
            p.bottom_left_x.to_bits(),
        ]);
    }
    loan
}

fn delta_ink(snap: &Snapshot, id: u32, dark: bool, kind: u32) -> [u32; 10] {
    let text = snap.row::<TextColour>(id);
    let image = snap.row::<ImageStyle>(id);
    [
        kind,
        Kind::Image as u32,
        snap.row::<ImageSource>(id).map_or(0, |(s, _)| s.kind),
        dark as u32,
        text.is_some() as u32,
        text.map_or(0, |(v, _)| v.light),
        text.map_or(0, |(v, _)| v.dark),
        image.map_or(0, |(v, _)| v.tint),
        image.map_or(0, |(v, _)| v.light),
        image.map_or(0, |(v, _)| v.dark),
    ]
}

fn delta_features() -> u32 {
    cfg!(exact_native) as u32
        | ((cfg!(any(exact_back_fence, not(target_os = "android"))) as u32) << 1)
        | ((cfg!(all(feature = "tier2-text", exact_tier2_text)) as u32) << 2)
        | ((cfg!(all(exact_native, exact_video)) as u32) << 3)
        | ((cfg!(exact_vectors) as u32) << 4)
        | ((cfg!(all(exact_native, exact_transforms)) as u32) << 5)
        | ((cfg!(all(exact_native, exact_dialogs)) as u32) << 6)
        | ((cfg!(all(exact_native, exact_native_views)) as u32) << 7)
}
