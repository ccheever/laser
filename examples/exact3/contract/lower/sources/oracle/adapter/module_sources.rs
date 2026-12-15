use crate::{LowerError, Lowerer, pack::Pack};
use contract_syntax::{File, ModuleKind, Node};
use contract_types::{ComponentTypes, Ty};
use std::collections::BTreeMap;

fn substitute(s: &str) -> [Option<String>; 2] {
    let mut dst = vec![0; s.len()];
    let mut lens = [0; 2];
    let mut tape = vec![0; s.len()];
    assert_eq!(
        cl_ffi::cl_sources_substitute(s.as_bytes(), &mut tape, &mut dst, &mut lens).unwrap(),
        0
    );
    let mut at = 0;
    lens.map(|n| {
        if n == u32::MAX {
            None
        } else {
            let text = std::str::from_utf8(&dst[at..at + n as usize]).unwrap();
            at += n as usize;
            Some(text.to_owned())
        }
    })
}

impl Lowerer<'_> {
    pub(crate) fn declare_module_sources(
        &mut self,
        file: &File,
        root: &ComponentTypes,
        view: &[Node],
    ) -> Result<(), Vec<LowerError>> {
        let mut p = Pack::default();
        let mut signatures = vec![];
        for (name, ty) in &root.sources {
            let r = p.text(name);
            p.rows.extend(r);
            p.rows.push(0);
            signatures.push((name.clone(), Some(ty.clone())));
        }
        for decl in file.collections() {
            if let Some(from) = decl.served.as_ref() {
                let r = p.text(&from.source);
                p.rows.extend(r);
                p.rows.push(crate::pack::count(from.arguments.len()));
                signatures.push((
                    from.source.clone(),
                    Some((vec![], Ty::List(Box::new(Ty::Record(decl.shape.clone()))))),
                ));
            }
        }
        let start = p.rows.len();
        let mut schemes = vec![];
        for m in &file.modules {
            let [owner, scheme] = substitute(&m.substitute);
            for s in [
                &m.name,
                &m.extension,
                owner.as_deref().unwrap_or(""),
                scheme.as_deref().unwrap_or(""),
                &m.package,
                &m.request,
            ] {
                let r = p.text(s);
                p.rows.extend(r)
            }
            let mut options = vec![0; m.name.len() + 16];
            let n = cl_ffi::cl_sources_options(m.name.as_bytes(), &mut options).unwrap();
            assert_ne!(n, u32::MAX);
            options.truncate(n as usize);
            let options = String::from_utf8(options).unwrap();
            let answer = m
                .answers
                .as_ref()
                .map_or(Some(Ty::Unit), |a| self.types.shapes.resolve(a).ok());
            let flags = [
                owner.is_some(),
                scheme.is_some(),
                m.imported,
                m.handler.is_some(),
                m.data_only,
                m.view_only,
                m.kind == ModuleKind::Event,
                answer.is_some(),
                self.types.shapes.map.contains_key(&options),
            ];
            p.rows.push(
                flags
                    .into_iter()
                    .enumerate()
                    .fold(0, |bits, (i, x)| bits | ((x as u32) << i)),
            );
            schemes.push(scheme);
            signatures.push((
                m.name.clone(),
                answer.map(|t| (vec![Ty::Record(options)], t)),
            ));
        }
        let end = p.rows.len();
        for v in crate::native_typed::used_extensions(&self.cx, view) {
            let r = p.text(&v);
            p.rows.extend(r);
        }
        let mut work = vec![0; 2 * file.modules.len()];
        let mut dst = vec![0; 1 + signatures.len() * 3];
        let status = cl_ffi::cl_declare_module_sources(
            &p.data,
            &p.rows[..start],
            &p.rows[start..end],
            &p.rows[end..],
            &mut work,
            &mut dst,
        )
        .unwrap();
        if status == 1 {
            let (i, j) = (dst[0] as usize, dst[1] as usize);
            let m = &file.modules[j];
            let mut msg = vec![0; 256 + p.data.len()];
            let n = cl_ffi::cl_sources_scheme_message(
                schemes[j].as_ref().unwrap().as_bytes(),
                file.modules[i].package.as_bytes(),
                m.package.as_bytes(),
                &mut msg,
            )
            .unwrap();
            return Err(crate::err_one(
                "bake-scheme-twice",
                std::str::from_utf8(&msg[..n as usize]).unwrap(),
                m.span,
            ));
        }
        assert_eq!(status, 0);
        let rows = &dst[1..1 + 3 * dst[0] as usize];
        let mut sources = BTreeMap::new();
        for r in rows.chunks_exact(3) {
            let (name, sig) = &signatures[r[0] as usize];
            let (mut params, ty) = sig.clone().unwrap();
            if r[0] as usize >= start / 3 {
                params.truncate(r[2] as usize);
            }
            sources.insert(name.clone(), (params, ty));
        }
        let fetches = self.declared_sources(file, &mut sources)?;
        for (name, (params, _)) in &sources {
            self.source_params.insert(name.clone(), params.clone());
        }
        for r in rows.chunks_exact(3) {
            let name = &signatures[r[0] as usize].0;
            let (params, ty) = &sources[name];
            let ids = params
                .iter()
                .map(|p| self.ty_id(p))
                .collect::<Result<Vec<_>, _>>()?;
            let ty = self.ty_id(ty)?;
            let id = self.b.source(name, &ids, ty);
            if let Some(f) = fetches.get(name) {
                if let Some(secret) = &f.secret {
                    self.source_secrets.insert(name.clone(), secret.clone());
                }
                let params: Vec<_> = f.params.iter().map(String::as_str).collect();
                let headers: Vec<_> = f
                    .headers
                    .iter()
                    .map(|(n, v)| (n.as_str(), v.as_str()))
                    .collect();
                self.b.fetch(
                    id,
                    &f.method,
                    &f.url,
                    &f.origin,
                    &params,
                    &headers,
                    f.body,
                    &f.document,
                    &f.pointer,
                );
            }
            if let Some(m) = file.modules.get(r[1] as usize) {
                self.b.module(
                    id,
                    (&m.extension, &m.package),
                    &m.declared,
                    m.kind == ModuleKind::Send,
                    m.live,
                    &m.request,
                    m.sync.as_deref().unwrap_or(""),
                    &m.substitute,
                );
            }
        }
        Ok(())
    }
}
pub(crate) fn mark_compiled_effects(
    plan: &mut exact_plan::Plan,
    sources: &BTreeMap<String, (Vec<Ty>, Ty)>,
) {
    for i in 0..plan.modules.len() {
        let m = &plan.modules[i];
        let name = plan.str(plan.sources[m.source.0 as usize].name);
        let s = plan.str(m.substitute);
        let used = crate::pack::index(sources.keys().map(String::as_str), name).is_some();
        // Scratch and tape fit the input plus the inserted member. The
        // serialized form can grow again when numbers are normalized.
        let mut scratch = vec![0; s.len().checked_add(64).unwrap()];
        let mut tape = vec![0; scratch.len()];
        let mut dst = vec![0; s.len()];
        let n = loop {
            let count = cl_ffi::cl_mark_compiled_effects(
                s.as_bytes(),
                used,
                &mut tape,
                &mut scratch,
                &mut dst,
            )
            .unwrap();
            if count != u32::MAX {
                break count;
            }
            let cap = dst
                .len()
                .max(64)
                .checked_mul(2)
                .unwrap()
                .min(u32::MAX as usize - 1);
            assert!(cap > dst.len(), "module substitute exceeds ABI length");
            dst.resize(cap, 0);
        };
        if n > 0 {
            plan.set_module_substitute(i, std::str::from_utf8(&dst[..n as usize]).unwrap());
        }
    }
}
