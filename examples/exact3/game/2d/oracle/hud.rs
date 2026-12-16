pub(super) fn checks() {
    use std::panic::catch_unwind;
    // Observe ordered lookup and replacement on the actual private store.
    for seed in 1..=16u32 {
        let mut hud = ScreenHud::new();
        let mut random = seed;
        let mut trace = Vec::new();
        for _ in 0..24 {
            random = random.wrapping_mul(1664525).wrapping_add(1013904223);
            let word = random >> 16;
            let view = (word & 1 != 0).then_some(ViewId(u32::MAX));
            let slot = ((word >> 1) & 1) as u8;
            let bytes = if word & 4 == 0 { b"ab" } else { b"ac" };
            let owner = Owner::Instance { scope: (1,2), key: bytes.as_slice().into() };
            let parts = (word >> 3) & 1;
            let clip = (word & 16 != 0).then_some([word, 0, 0, 0]);
            let pos = hud.find_held(view,&owner,slot).unwrap_or(hud.held.len());
            hud.update_held(view,&owner,slot,parts,clip);
            trace.extend([word,pos as u32,hud.held.len() as u32]);
            for held in &hud.held {
                trace.extend([held.parts,held.clip.unwrap_or_default()[0]]);
            }
        }
        crate::row("heldpool",&trace);
    }
    for slot in 0..=u8::MAX {
        crate::row("hudbase", &[slot.into(), ScreenHud::base_part(slot)]);
    }
    for (width,left,dx) in std::hint::black_box([
        (-0.0f32,0.0,-0.0),(0.0,-0.0,-0.0),(-0.0,-0.0,-0.0),
        (f32::NAN,5.0,0.0),(5.0,f32::NAN,0.0),(5.0,6.0,0.0),(5.0,4.0,0.0),
    ]) {
        let p=HudAnchor::TopRight.place(Size{width,height:10.0},
            Insets{left,right:0.0,top:0.0,bottom:0.0},Vec2::ZERO,Vec2::new(dx,0.0));
        crate::row("zeroanchor",&[width.to_bits(),left.to_bits(),dx.to_bits(),p.x.to_bits()]);
    }
    for (extent,inset,length) in std::hint::black_box([
        (3.0f32,1e-8f32,3.0f32), (3.0,-1e-8,3.0), (3.0,1e-7,3.0),
        (16777216.0,0.25,16777216.0), (4.0,0.25,3.0),
    ]) {
        let p=HudAnchor::Center.place(Size{width:extent,height:extent},
            Insets{left:inset,right:0.0,top:inset,bottom:0.0},
            Vec2::new(length,length),Vec2::ZERO);
        crate::row("centering",&[extent.to_bits(),inset.to_bits(),length.to_bits(),p.x.to_bits(),p.y.to_bits()]);
    }
    for i in 0..9 {
        let anchor = [
            HudAnchor::TopLeft,
            HudAnchor::TopCenter,
            HudAnchor::TopRight,
            HudAnchor::CenterLeft,
            HudAnchor::Center,
            HudAnchor::CenterRight,
            HudAnchor::BottomLeft,
            HudAnchor::BottomCenter,
            HudAnchor::BottomRight,
        ][i];
        for size in [
            Size {
                width: 200.,
                height: 100.,
            },
            Size {
                width: 1.,
                height: 2.,
            },
        ] {
            let safe = Insets {
                left: 12.,
                right: 12.,
                top: 12.,
                bottom: 12.,
            };
            let p = anchor.place(size, safe, Vec2::new(24., 20.), Vec2::new(4., 4.));
            crate::row(
                "anchor",
                &[
                    i as u32,
                    size.width.to_bits(),
                    size.height.to_bits(),
                    p.x.to_bits(),
                    p.y.to_bits(),
                ],
            );
        }
    }
    for layer in [i16::MIN, -1, 0, 1, i16::MAX] {
        for order in [i32::MIN, -1, 0, 1, i32::MAX] {
            let key = ScreenHud::sort_key(layer, order);
            crate::row(
                "hudkey",
                &[
                    layer as u16 as u32,
                    order as u32,
                    key as u32,
                    (key >> 32) as u32,
                ],
            );
        }
    }
    for x in [0., 1., -1., -0., f32::NAN, f32::INFINITY] {
        for y in [0., 1., -1., -0., f32::NAN, f32::INFINITY] {
            for (pos, size) in [(Vec2::new(x, y), Vec2::ONE), (Vec2::ZERO, Vec2::new(x, y))] {
                let rect = catch_unwind(|| ScreenHud::validate_rect("rect", pos, size)).is_ok();
                let text = catch_unwind(|| {
                    ScreenHud::validate_text_look("text", pos, size.x, crate::refusal::text_size)
                });
                let status = match text {
                    Ok(()) => 0,
                    Err(e) => {
                        if e.downcast_ref::<String>()
                            .is_some_and(|s| s.contains("position"))
                        {
                            1
                        } else {
                            2
                        }
                    }
                };
                crate::row(
                    "hudvalid",
                    &[
                        pos.x.to_bits(),
                        pos.y.to_bits(),
                        size.x.to_bits(),
                        size.y.to_bits(),
                        rect as u32,
                        status,
                    ],
                );
            }
        }
    }
}
