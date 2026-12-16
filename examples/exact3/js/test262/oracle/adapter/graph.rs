use crate::ffi::{t262_capacity, t262_graph_origin, t262_publish, t262_search, T262Index, T262Row};

struct Fixtures<'p, 'a> {
    program: &'p Program<'a>,
    state: T262Index,
    rows: Vec<T262Row>,
    data: Vec<u8>,
}

fn extend_loan<T: Default>(loan: &mut Vec<T>, extra: usize) {
    let cap =
        t262_capacity(loan.len().try_into().unwrap(), extra.try_into().unwrap()).unwrap() as usize;
    assert!(cap > loan.len(), "exhausted ABI loan");
    loan.resize_with(cap, T::default);
}

impl Fixtures<'_, '_> {
    fn record(&mut self, event: u32, key: &str) {
        loop {
            match t262_publish(
                &mut self.state,
                &mut self.rows,
                &mut self.data,
                key.as_bytes(),
                event,
            )
            .unwrap()
            {
                0 => return,
                1 => extend_loan(&mut self.rows, 1),
                2 => extend_loan(&mut self.data, key.len()),
                _ => unreachable!(),
            }
        }
    }
    fn origin(&self, message: &str) -> Option<Origin> {
        let mut out = vec![0; 960];
        loop {
            let r = t262_graph_origin(
                &self.state,
                &self.rows,
                &self.data,
                message.as_bytes(),
                &mut out,
            )
            .unwrap();
            if r as u32 == u32::MAX {
                extend_loan(&mut out, 1);
                continue;
            }
            out.truncate(r as u32 as usize);
            let s = String::from_utf8(out).unwrap();
            return match r >> 32 {
                0 => None,
                1 => Some(Origin::Unresolved(s)),
                2 => Some(Origin::Link(s)),
                _ => unreachable!(),
            };
        }
    }
}

impl ModuleResolver for Fixtures<'_, '_> {
    fn resolve(&mut self, req: ResolveRequest<'_>) -> Result<ResolvedModule, ResolveError> {
        let importer = req.importer_id;
        let reachable = t262_search(
            &mut self.rows,
            &self.data,
            importer.unwrap_or("").as_bytes(),
            self.state.size,
        )
        .unwrap()
            >> 32;
        let track = crate::ffi::t262_on_graph(
            req.import_kind == ImportKind::DynamicImport,
            importer.is_none(),
            reachable != 0,
        )
        .unwrap();
        let program = self.program;
        let result = (|| {
            let Some(from) = importer else {
                return Ok(module(
                    program.path.into(),
                    program.text[program.prelude_len..].into(),
                    ModuleFormat::Esm,
                ));
            };
            let spec = req.specifier;
            let id = crate::suite::resolve(from, spec).ok_or_else(|| engine_text(0, spec, ""))?;
            let format =
                match crate::ffi::t262_format(req.import_kind == ImportKind::Asset, id.as_bytes())
                    .unwrap()
                {
                    0 => ModuleFormat::Esm,
                    1 => ModuleFormat::Json,
                    e => return Err(engine_text(e, &id, "")),
                };
            let source = (program.fixture)(from, spec).ok_or_else(|| engine_text(1, spec, ""))?;
            if crate::ffi::t262_inspect(&self.state, track, format == ModuleFormat::Json).unwrap() {
                if let Err((detail, _)) = front_end(&source, Kind::Module) {
                    self.record(3, &engine_text(4, &id, &detail));
                }
            }
            Ok(module(id, source, format))
        })();
        if track {
            match &result {
                Ok(m) => self.record(if m.format == ModuleFormat::Json { 2 } else { 1 }, &m.id),
                Err(why) => self.record(4, why),
            }
        }
        result.map_err(ResolveError::new)
    }
}
