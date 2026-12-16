use ses_bindings as k;

// No request escapes this borrow. Engine, table, components and response
// each have a separate, one-entry namespace scoped to the current call.
fn read<T>(
    engine: &CoreEngine,
    method: u32,
    argument: u64,
    column: i64,
    issue: impl FnOnce(u64) -> Option<T>,
) -> Option<T> {
    let locations = CoreEngine::development_locations(engine);
    let handles = k::SesLocations {
        development: u32::from(locations.is_some()),
        components: u32::from(locations.and_then(|(_, c)| c).is_some()),
    };
    let mut r = k::SesReader::default();
    assert!(k::ses_sources_reader(&mut r, 1, 1, handles).unwrap());
    let action = k::ses_sources_query(&mut r, method, argument, column).unwrap();
    if action == 0 {
        return None;
    }
    assert_eq!(action, if method == 11 { 2 } else { 1 });
    let serial = r.serial;
    let result = issue(r.argument);
    match k::ses_sources_result(&mut r, 1, serial, u32::from(result.is_some())).unwrap() {
        0 => None,
        1 => Some(result.unwrap()),
        _ => panic!("invalid provenance completion"),
    }
}

fn position(p: exact_core_engine::Place) -> String {
    let mut dst = vec![0; p.file.len() + 22];
    let len = k::ses_sources_position(p.file.as_bytes(), p.line, p.col, &mut dst).unwrap();
    dst.truncate(len.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

impl Provenance for CoreEngine {
    fn detail(&self, turn: u64) -> Option<Detail> {
        read(self, 1, turn, -1, |t| CoreEngine::detail(self, t)).cloned()
    }
    fn declared(&self, kind: Declaration, name: &str) -> Option<String> {
        read(self, 2, 1, -1, |_| CoreEngine::declared(self, kind, name)).map(position)
    }
    fn place(&self, source: exact_engine_api::Source) -> Option<String> {
        read(self, 3, 1, -1, |_| CoreEngine::source_place(self, source)).map(position)
    }
    fn mounted(&self, sites: &[u64]) -> Vec<exact_engine_api::Mounted> {
        read(self, 4, 1, -1, |_| Some(CoreEngine::mounted(self, sites))).unwrap()
    }
    fn mounted_at(&self, at: &SourcePosition) -> Option<Located> {
        mounted_at(self, at)
    }
    fn enclosing_callers(&self, use_id: u32) -> Option<Vec<Place>> {
        enclosing_callers(self, use_id)
    }
    fn development_locations(&self) -> Option<DevelopmentLocations<'_>> {
        read(self, 7, 0, -1, |_| CoreEngine::development_locations(self))
    }
    fn plain_mounts(&self) -> Option<Vec<(u64, Vec<String>)>> {
        read(self, 8, 0, -1, |_| CoreEngine::plain_mounts(self))
    }
    fn scene(&self) -> Vec<exact_engine_api::Mounted> {
        read(self, 9, 0, -1, |_| Some(CoreEngine::scene(self))).unwrap()
    }
    fn selection_scene(&self) -> Vec<SelectionMount> {
        read(self, 10, 0, -1, |_| Some(CoreEngine::selection_scene(self))).unwrap()
    }
    fn located(&mut self, kind: u8, id: u64) -> Option<String> {
        read(self, 11, id, -1, |node| {
            CoreEngine::located(self, kind, node)
        })
        .map(position)
    }
    fn excluded(&self, test_id: &str) -> Option<Vec<Exclusion>> {
        read(self, 12, 1, -1, |_| CoreEngine::excluded(self, test_id))
    }
}

pub(super) fn mounted_at(engine: &CoreEngine, at: &SourcePosition) -> Option<Located> {
    let column = k::ses_provenance_request(at.col.is_some(), at.col.unwrap_or_default()).unwrap();
    let (place, sites, nodes) = read(engine, 5, 0, column, |col| {
        engine.mounted_at(&at.file, at.line, col as u32)
    })?;
    Some(Located {
        file: place.path,
        range: place.range,
        position: place.position,
        sites,
        nodes,
    })
}

pub(super) fn enclosing_callers(engine: &CoreEngine, use_id: u32) -> Option<Vec<Place>> {
    read(engine, 6, use_id.into(), -1, |id| {
        let calls = engine.enclosing_callers(id as u32)?.collect::<Vec<_>>();
        let mut bytes = Vec::new();
        let mut ends = Vec::new();
        for (path, _) in &calls {
            bytes.extend_from_slice(path.as_os_str().as_encoded_bytes());
            ends.push(bytes.len().try_into().unwrap());
        }
        if !k::ses_provenance_callers(&bytes, &ends).unwrap() {
            return None;
        }
        Some(
            calls
                .into_iter()
                .map(|(file, [start, end])| Place {
                    file: file.to_str().unwrap().into(),
                    start,
                    end,
                })
                .collect(),
        )
    })
}
