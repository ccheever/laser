fn device(pacing: Paced, visible: bool) -> MetalDevice {
    let layer = Surface {
        pacing,
        layer: (),
        presentations: None,
        source: surface::NextDrawable::NextFromLayer,
        visible,
        stopped: None,
    };
    MetalDevice {
        layers: [(5, layer)].into(),
        pacing_seed: Default::default(),
    }
}
fn device_paths() {
    for kind in 0..4 {
        let mode = match kind {
            0 => Paced::Off("off"),
            1 => Paced::Link(pacer()),
            2 => Paced::Stopping(pacer(), "end"),
            _ => Paced::Undetached("error".into()),
        };
        let d = device(mode, true);
        for probe in [false, true] {
            for id in [5, 7] {
                let reply = if probe {
                    d.pacing_probe(id).map(drop)
                } else {
                    d.pacer(id).map(drop)
                };
                let status = match reply {
                    Ok(()) => 0,
                    Err(e) if e == "Metal layer is not attached" => 1,
                    Err(e) if e == "Metal layer is not paced; fix: call pace_metal_layer" => 2,
                    other => panic!("{other:?}"),
                };
                println!(
                    "gm_pacing_access(attached: {}, kind: {kind}, probe: {probe})=={status}",
                    id == 5
                );
            }
        }
    }
    ffi::CLASSES.set((true, false));
    for message in [
        "",
        "replace the laye",
        "replace the layer",
        "replace the layers",
        "fix: replace the layer",
        "replace the  layer",
        "Replace the layer",
        "xreplace the layery",
        "rreplace the layer",
        "failed; replace the layer; retry",
    ] {
        let mut d = device(Paced::Off("old"), true);
        ffi::FAILURE.set(Some(message.into()));
        assert_eq!(d.pace_metal_layer(5, None).unwrap_err(), message);
        let quarantined = matches!(d.layers[&5].pacing, Paced::Undetached(_));
        println!("gm_pacing_quarantine(reason: b{message:?})=={quarantined}");
    }
    for mask in 0..8 {
        let visible = mask & 1 != 0;
        let pending = mask & 2 != 0;
        let fault = mask & 4 != 0;
        let p = pacer();
        if pending {
            p.shared.slot().pending = Some(loan(5)).into();
        }
        if fault {
            p.shared.fault("native".into());
        }
        let mut d = device(Paced::Link(p), visible);
        let answer = d.next_display_update(5, Duration::ZERO);
        let s = &d.layers[&5];
        let action = match (answer, s.stopped) {
            (Ok(None), None) => 0,
            (Ok(Some(u)), None)
                if u.serial == 5 && matches!(s.source, surface::NextDrawable::Paced(_)) =>
            {
                2
            }
            (Ok(None), Some("CAMetalDisplayLink delivered no update in time")) => 3,
            (Err(e), Some("CAMetalDisplayLink faulted")) if e == "native" => 4,
            _ => panic!("unexpected handoff"),
        };
        println!(
            "gm_test_handoff(visible: {visible}, pending: {pending}, fault: {fault}, action: {action})"
        );
    }
}
impl Pacer {
    fn probe(&self) -> PacingProbe {
        PacingProbe {
            shared: Arc::downgrade(&self.shared),
            link: None,
        }
    }
}
