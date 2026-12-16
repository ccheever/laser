use ses_bindings as k;

fn begin(
    engine: &CoreEngine,
    method: u32,
    argument: u64,
    col: Option<u32>,
) -> Option<k::SesReader> {
    let locations = CoreEngine::development_locations(engine);
    let handles = k::SesLocations {
        development: u32::from(locations.is_some()),
        components: u32::from(locations.and_then(|(_, c)| c).is_some()),
    };
    let mut r = k::SesReader::default();
    match k::ses_sources_begin(
        &mut r,
        handles,
        method,
        argument,
        col.is_some(),
        col.unwrap_or_default(),
    )
    .unwrap()
    {
        0 => None,
        1 | 2 => Some(r),
        _ => unreachable!(),
    }
}

fn finish<T>(mut r: k::SesReader, result: Option<T>) -> Option<T> {
    let serial = r.serial;
    match k::ses_sources_result(&mut r, 1, serial, u32::from(result.is_some())).unwrap() {
        0 => None,
        1 => Some(result.unwrap()),
        _ => panic!("invalid provenance completion"),
    }
}

fn position(p: exact_core_engine::Place) -> String {
    let mut dst = vec![0; (p.file.len() + 22).min(u32::MAX as usize)];
    let len = k::ses_sources_position(p.file.as_bytes(), p.line, p.col, &mut dst).unwrap();
    dst.truncate(len.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}

impl Provenance for CoreEngine {
    fn detail(&self, turn: u64) -> Option<Detail> {
        let r = begin(self, 1, turn, None)?;
        let result = CoreEngine::detail(self, r.argument);
        finish(r, result).cloned()
    }
    fn declared(&self, kind: Declaration, name: &str) -> Option<String> {
        finish(
            begin(self, 2, 1, None)?,
            CoreEngine::declared(self, kind, name),
        )
        .map(position)
    }
    fn place(&self, source: exact_engine_api::Source) -> Option<String> {
        finish(
            begin(self, 3, 1, None)?,
            CoreEngine::source_place(self, source),
        )
        .map(position)
    }
    fn mounted(&self, sites: &[u64]) -> Vec<exact_engine_api::Mounted> {
        finish(
            begin(self, 4, 1, None).unwrap(),
            Some(CoreEngine::mounted(self, sites)),
        )
        .unwrap()
    }
    fn mounted_at(&self, at: &SourcePosition) -> Option<Located> {
        mounted_at(self, at)
    }
    fn enclosing_callers(&self, use_id: u32) -> Option<Vec<Place>> {
        enclosing_callers(self, use_id)
    }
    fn development_locations(&self) -> Option<DevelopmentLocations<'_>> {
        finish(
            begin(self, 7, 0, None)?,
            CoreEngine::development_locations(self),
        )
    }
    fn plain_mounts(&self) -> Option<Vec<(u64, Vec<String>)>> {
        finish(begin(self, 8, 0, None)?, CoreEngine::plain_mounts(self))
    }
    fn scene(&self) -> Vec<exact_engine_api::Mounted> {
        finish(
            begin(self, 9, 0, None).unwrap(),
            Some(CoreEngine::scene(self)),
        )
        .unwrap()
    }
    fn selection_scene(&self) -> Vec<SelectionMount> {
        finish(
            begin(self, 10, 0, None).unwrap(),
            Some(CoreEngine::selection_scene(self)),
        )
        .unwrap()
    }
    fn located(&mut self, kind: u8, id: u64) -> Option<String> {
        let r = begin(self, 11, id, None)?;
        let result = CoreEngine::located(self, kind, r.argument);
        finish(r, result).map(position)
    }
    fn excluded(&self, test_id: &str) -> Option<Vec<Exclusion>> {
        finish(
            begin(self, 12, 1, None)?,
            CoreEngine::excluded(self, test_id),
        )
    }
}

pub(super) fn mounted_at(engine: &CoreEngine, at: &SourcePosition) -> Option<Located> {
    let r = begin(engine, 5, 0, at.col)?;
    let result = engine.mounted_at(&at.file, at.line, r.argument as u32);
    let (place, sites, nodes) = finish(r, result)?;
    Some(Located {
        file: place.path,
        range: place.range,
        position: place.position,
        sites,
        nodes,
    })
}

pub(super) fn enclosing_callers(engine: &CoreEngine, use_id: u32) -> Option<Vec<Place>> {
    let r = begin(engine, 6, use_id.into(), None)?;
    let Some(calls) = engine.enclosing_callers(r.argument as u32) else {
        return finish(r, None);
    };
    let mut chain = k::SesSourceIndex::default();
    let mut rows = Vec::new();
    let mut bytes = Vec::new();
    for (path, [first, last]) in calls {
        let name = path.as_os_str().as_encoded_bytes();
        loop {
            match k::ses_sources_caller(&mut chain, &mut rows, &mut bytes, name, first, last)
                .unwrap()
            {
                1 => break,
                0 => return finish(r, None),
                -1 => grow(&mut rows),
                -2 => grow(&mut bytes),
                _ => unreachable!(),
            }
        }
    }
    let places = rows[..chain.count as usize]
        .iter()
        .map(|row| {
            let p = row.path;
            Place {
                file: std::str::from_utf8(&bytes[p.start as usize..(p.start + p.size) as usize])
                    .unwrap()
                    .into(),
                start: row.first,
                end: row.last,
            }
        })
        .collect();
    finish(r, Some(places))
}

fn grow<T: Default + Clone>(loan: &mut Vec<T>) {
    let n = loan
        .len()
        .saturating_mul(2)
        .saturating_add(8)
        .min(u32::MAX as usize);
    assert!(n > loan.len(), "single caller loan exhausted");
    loan.resize(n, T::default());
}
