// Observation only, appended inside the scratch map module so the probe
// can borrow the exact private dictionaries of a live mapped compilation.
impl SourceMap {
    pub(crate) fn publish_observe_declarations(
        &self,
        plan: &exact_plan::Plan,
        local: bool,
        secondary: bool,
    ) -> Result<Option<PublicationDeclarations>, String> {
        // Each field dictionary contains just this map's corresponding
        // entry (ID 0). The two possible Plan references share a dictionary.
        let none = u32::MAX;
        let id = |present| if present { 0 } else { none };
        let counts = ["widgets", "live_activities", "watch"].map(|key| {
            self.sources
                .manifest
                .as_ref()
                .and_then(|m| m.json.get(key))
                .map_or(0, |v| {
                    v.as_array()
                        .map_or(none, |a| u32::try_from(a.len()).unwrap_or(none))
                })
        });
        let fields = [
            0,
            0,
            id(self.snapshot_input.is_some()),
            0,
            0,
            id(self.collection.is_some()),
            counts[0],
            counts[1],
            counts[2],
            self.wrote_notfound.into(),
        ];
        let exports = self
            .sources
            .app_design_source
            .and_then(|i| crate::typescript::design_exports_from(&self.sources.texts[i]));
        let mut widget = None;
        let mut text = None;
        let mut admitted = false;
        let mut error = None;
        loop {
            let mut words = [none; 3];
            let stage = cli_k::cli_surface_declarations(
                &fields,
                0,
                0,
                0,
                id(exports.is_some()),
                local,
                secondary,
                admitted,
                if widget.is_some() { 1 } else { none },
                error.is_none(),
                text.is_some() || error.is_some(),
                id(text.is_some()),
                error.is_none(),
                &mut words,
            )
            .unwrap();
            match stage {
                0 => return Ok(None),
                1 => {
                    assert!(!admitted);
                    assert_eq!(&words[..2], &[0, 0]);
                    let (root, file) = self.snapshot_input.as_deref().unwrap();
                    match crate::snapshot::admitted_source_plan(
                        root,
                        file,
                        &self.sources,
                        plan,
                        words[2] != 0,
                    ) {
                        Ok(v) => widget = v,
                        Err(e) => error = Some(e),
                    }
                    admitted = true;
                }
                2 => {
                    assert!(text.is_none() && error.is_none());
                    let selected = [Some(plan), widget.as_ref()][words[0] as usize].unwrap();
                    let names = if words[1] == none {
                        None
                    } else {
                        assert_eq!(words[1], 0);
                        exports.as_deref()
                    };
                    match crate::typescript_exporting(selected, names, &[]) {
                        Ok(v) => text = Some(v),
                        Err(e) => error = Some(e),
                    }
                }
                3 => return Err(error.unwrap()),
                4 => {
                    assert_eq!(words[0], 0);
                    return Ok(Some(PublicationDeclarations {
                        text: text.unwrap(),
                        replay: words[1] != 0,
                        widget_sources: match words[2] {
                            u32::MAX => None,
                            1 => Some(widget.unwrap()),
                            _ => unreachable!(),
                        },
                    }));
                }
                _ => panic!("invalid declaration stage {stage}"),
            }
        }
    }
}
