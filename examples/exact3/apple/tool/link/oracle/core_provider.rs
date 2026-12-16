#[test]
fn link_core_state() {
    let mut actions = vec![BuildAction::Link];
    for own in [Own::Core, Own::Seed, Own::Tier2, Own::DynamicCore] {
        actions.extend([BuildAction::LinkOwn(own), BuildAction::LinkObserved(own)]);
    }
    for action in actions {
        let selected = Selected::of(&action);
        let state = selected.state();
        let mut expected = vec![];
        selected.mark(&mut expected);
        let got = words(output(|dst| k::at_core_mark(state, dst)))
            .into_iter()
            .map(|p| root().join(p))
            .collect::<Vec<_>>();
        assert_eq!(got, expected);
        for engine in [false, true] {
            for canvas in [false, true] {
                let mut expected = vec![];
                selected.link_frameworks(canvas, engine, &mut expected);
                assert_eq!(
                    words(output(|dst| k::at_core_frameworks(
                        state, canvas, engine, dst
                    ))),
                    expected
                );
            }
        }
        for plist in [
            "",
            "prefix</dict></plist>",
            "</dict></plist>é</dict></plist>",
        ] {
            assert_eq!(
                text(output(|dst| k::at_core_named(state, plist.as_bytes(), dst))),
                selected.named(plist.into())
            );
        }
    }
}
