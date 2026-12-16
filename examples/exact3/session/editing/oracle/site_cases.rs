use crate::site_sources::Sources;
use exact_session_host::selection::{Identity, SourceIdentity};
use std::path::Path;
include!("site_input.rs");
include!("site_types.rs");
#[cfg(adapted)]
include!("site_adapter.rs");
#[cfg(not(adapted))]
include!("stock_site.rs");

#[cfg(not(adapted))]
impl SiteLoans {
    fn references(&self) -> [u32; 8] {
        let mut out = [0; 8];
        for range in [0..3, 3..5, 5..8] {
            let mut ids = std::collections::BTreeMap::new();
            for index in range {
                if let Some(value) = &self.values[index] {
                    let next = ids.len() as u32 + 1;
                    out[index] = *ids.entry(value).or_insert(next);
                }
            }
        }
        out
    }
}

fn current_sites() {
    use exact_engine_api::{ComponentUseSource, Mounted, Site, Source};
    let app = tempfile::tempdir().unwrap();
    let root = app.path();
    let file = "app.contract";
    std::fs::write(
        root.join(file),
        "component App\n  view\n    text \"A\" testId=\"save\"\n",
    )
    .unwrap();
    let graph = Sources::read(root).unwrap();
    let revision = graph.file_revision(file).unwrap();
    for index in 0..21 {
        let mut site = Site {
            declaration: Some(1),
            source: Source {
                file: 1,
                start: 25,
                end: 29,
            },
            tokens: Vec::new(),
            contract_revision: None,
            instance: None,
        };
        let call = ComponentUseSource {
            use_id: 0,
            source: Source {
                file: 1,
                start: 3,
                end: 9,
            },
            file: Some(file.into()),
        };
        let mut name = file.to_string();
        if index == 8 {
            name = "missing.contract".into();
        }
        let place = Place::at(name.clone(), &site);
        let mut selected = Selected {
            node: Mounted {
                node: Some(47),
                site: 4,
                keys: Some(vec!["row".into()]),
                test_id: Some("save".into()),
                use_id: None,
            },
            place: place.clone(),
            source_revision: graph.revision().into(),
            presented_revision: 64,
        };
        let mut identity = Identity {
            place: place.clone(),
            revision: revision.into(),
            use_id: None,
            call: None,
            enclosing: None,
            keys: vec!["row".into()],
            anchor: None,
        };
        let mut held = false;
        if index >= 9 {
            site.instance = Some(call.clone());
            selected.node.use_id = Some(0);
        }
        match index {
            0 | 8 | 9 => (),
            1 => selected.node.test_id = None,
            2 => selected.node.test_id = Some(String::new()),
            3 => selected.place.start += 1,
            4 => selected.source_revision = "old".into(),
            5 => held = true,
            6 => {
                held = true;
                identity.keys.clear();
            }
            7 => {
                held = true;
                identity.place.end += 1;
            }
            10 => selected.node.use_id = Some(1),
            11 => site.instance.as_mut().unwrap().file = None,
            12 => site.instance.as_mut().unwrap().file = Some("missing".into()),
            13..=18 => {
                held = true;
                identity.use_id = Some(0);
                identity.call = Some(SourceIdentity {
                    place: Place {
                        file: file.into(),
                        start: 3,
                        end: 9,
                    },
                    revision: revision.into(),
                    slice: Some("saved".into()),
                });
                match index {
                    14 => identity.call = None,
                    15 => identity.call.as_mut().unwrap().revision = "stale".into(),
                    16 => identity.use_id = Some(12),
                    17 => site.instance.as_mut().unwrap().file = None,
                    18 => selected.node.keys = None,
                    _ => (),
                }
            }
            19 => selected.place.file = "another.contract".into(),
            20 => {
                selected.node.node = Some(u32::MAX);
                selected.node.test_id = None;
            }
            _ => unreachable!(),
        }
        let held = held.then_some(&identity);
        let mut loan = SiteLoans::capture(&place, &selected, &site, held);
        let mut failed = 0;
        let mut error = String::new();
        if let Err(message) = graph.verify(&selected.source_revision, &name) {
            failed = 2;
            error = message;
        }
        if let Some(id) = held {
            match graph.resolve(id) {
                Ok(expected) => loan.at(6, &expected),
                Err(stale) => {
                    failed = 3;
                    error = stale.message();
                }
            }
        }
        loan.words[16] = u32::from(graph.file_revision(&name).is_some());
        let mapped = site.instance.as_ref().and_then(|call| {
            let file = call.file.as_ref()?;
            Some(SourceIdentity {
                place: Place {
                    file: file.clone(),
                    start: call.source.start,
                    end: call.source.end,
                },
                revision: graph.file_revision(file)?.into(),
                slice: None,
            })
        });
        if mapped.is_some() {
            loan.words[18] = 2;
        }
        println!("{}", json!(["site_refs", index, loan.packet(), loan.references()]));
        let result = selected_site(root, selected.clone(), name, &site, held);
        let out = match result {
            Ok((label, site_out)) => {
                assert_eq!(site_out.place, place);
                assert_eq!(site_out.revision, revision);
                assert!(site_out.held.is_none());
                let component = site_out.component.map(|(index, id)| (index, id.0));
                if let Some((index, id)) = component {
                    assert_eq!(index, selected.node.site as usize);
                    assert_eq!(id, site.instance.as_ref().unwrap().use_id);
                }
                let call = match &site_out.call {
                    None => 0,
                    Some(c) if Some(c) == held.and_then(|id| id.call.as_ref()) => 1,
                    Some(c) => {
                        assert_eq!(Some(c), mapped.as_ref());
                        2
                    }
                };
                json!([
                    true,
                    label,
                    [loan.words[0], 1, u32::from(component.is_some()), call]
                ])
            }
            Err(diag) => json!([false, diag.message, diag.id]),
        };
        println!(
            "{}",
            json!([
                "site",
                index,
                loan.words,
                failed,
                error,
                selected.node.test_id,
                out
            ])
        );
    }
    // Borrowed handles can be absent, empty, equal, ordered or separate
    // despite sharing the same concatenated bytes.
    for index in 21..29 {
        let keys = |a: &str, b: &str| Some(SiteLoans::keys(&[a.into(), b.into()]));
        let mut loan = SiteLoans {
            values: [
                Some(Vec::new()),
                Some(b"a".to_vec()),
                Some(b"ab".to_vec()),
                keys("ab", "c"),
                keys("a", "bc"),
                Some(0u32.to_le_bytes().to_vec()),
                Some(1u32.to_le_bytes().to_vec()),
                Some(u32::MAX.to_le_bytes().to_vec()),
            ],
            words: [0; 21],
        };
        match index {
            21 => (),
            22 => loan.values[2] = loan.values[0].clone(),
            23 => loan.values[2] = loan.values[1].clone(),
            24 => loan.values[3] = Some(Vec::new()),
            25 => loan.values[3] = keys("a", "bc"),
            26 => {
                loan.values[5] = None;
                loan.values[7] = loan.values[6].clone();
            }
            27 => {
                loan.values[1] = None;
                loan.values[2] = Some(Vec::new());
                loan.values[3] = None;
                loan.values[4] = Some(Vec::new());
            }
            28 => loan.values = Default::default(),
            _ => unreachable!(),
        }
        println!("{}", json!(["site_refs", index, loan.packet(), loan.references()]));
    }
}
