// The loan is valid only while its owning Checked and syntax file are
// retained. The host carries the Rust API's references and string pool.
// The editable directory, type IDs, call tags and seal belong to K.
use contract_syntax::{Expr, Span};
use contract_types::{infer, Checked, Ref, Scope, Shapes, Ty, TypeError};
use ct_ffi::ffi as k;
pub const NONE: u32 = u32::MAX;
pub const FAILED: u32 = NONE - 1;

pub fn reference(r: Ref) -> (u32, u32) {
    match r {
        Ref::Slot(i) => (0, i),
        Ref::Derive(i) => (1, i),
        Ref::Resource(i) => (2, i),
        Ref::Mutation(i) => (3, i),
        Ref::Action(i) => (4, i),
        Ref::Prop(i) => (5, i),
        Ref::Param(i) => (6, i),
        Ref::Item(i) => (7, i),
        Ref::Index(i) => (8, i),
        Ref::Bound(i) => (9, i),
        Ref::Local(i) => (10, i),
    }
}

#[derive(Default)]
pub struct Publication {
    pub directory: super::scopes::Directory,
    pub header: [u32; 7],
    pub types: Vec<u32>,
    // Only the mixed driver's materializer needs the typed Rust values.
    pub mirror: Option<Vec<Ty>>,
    pub edges: Vec<u32>,
    pub ranges: Vec<u32>,
    pub pool: Vec<u8>,
    pub entries: Vec<u32>,
    pub errors: Vec<u32>,
    pub strings: Vec<String>,
    pub spans: Vec<Span>,
}

impl Publication {
    pub fn open(generation: u32, file: u32, expansion: u32, directory: u32) -> Self {
        let mut p = Self {
            types: vec![0; 3],
            ranges: vec![generation, 0, 0],
            ..Self::default()
        };
        assert_eq!(
            k::ct_publish_begin(
                &mut p.header,
                &mut p.types,
                generation,
                file,
                expansion,
                directory
            ),
            Ok(1)
        );
        p
    }
    pub fn name(&mut self, s: &str) -> u32 {
        if let Some(i) = self.strings.iter().position(|x| x == s) {
            return i.try_into().unwrap();
        }
        let index = self.strings.len().try_into().unwrap();
        self.strings.push(s.to_owned());
        index
    }
    pub fn intern(&mut self, tag: u32, first: u32, aux: u32, items: &[u32]) -> u32 {
        self.types.resize(7 + 4 * self.types[1] as usize, 0);
        self.edges.resize(self.types[2] as usize + items.len(), 0);
        let result = k::ct_publish_type(
            &self.header,
            &mut self.types,
            &mut self.edges,
            self.header[0],
            tag,
            first,
            aux,
            items,
        )
        .unwrap();
        assert!(result < FAILED - 1 && result < self.types[1]);
        result
    }
    pub fn ty(&mut self, t: &Ty) -> u32 {
        use Ty::*;
        let (tag, first, aux, items) = match t {
            Enum(values) => (0, 0, 0, values.iter().map(|s| self.name(s)).collect()),
            Id(s, c) => (1, self.name(s), *c as u32, vec![]),
            TaggedEnum(s) => (2, self.name(s), 0, vec![]),
            Number => (3, 0, 0, vec![]),
            String => (4, 0, 0, vec![]),
            Bool => (5, 0, 0, vec![]),
            Unit => (6, 0, 0, vec![]),
            Option(x) => (7, self.ty(x), 0, vec![]),
            List(x) => (8, self.ty(x), 0, vec![]),
            BoundedList(x, m) => (9, self.ty(x), *m, vec![]),
            Record(s) => (10, self.name(s), 0, vec![]),
            Action(None) => (11, NONE, 0, vec![]),
            Action(Some(args)) => (11, 0, 0, args.iter().map(|x| self.ty(x)).collect()),
            Unknown => (12, 0, 0, vec![]),
        };
        let id = self.intern(tag, first, aux, &items);
        if let Some(types) = &mut self.mirror {
            if id as usize == types.len() {
                types.push(t.clone());
            }
        } else if self.ranges[1] == id {
            // Display delegates to the installed algebra formatter.
            let spelling = t.to_string();
            self.ranges.resize(self.ranges.len() + 2, 0);
            self.pool.resize(self.pool.len() + spelling.len(), 0);
            assert_eq!(
                k::ct_advice_record(
                    &mut self.ranges,
                    &mut self.pool,
                    &self.types,
                    self.header[0],
                    id,
                    spelling.as_bytes()
                ),
                Ok(2)
            );
        }
        id
    }

    pub fn expression(
        &mut self,
        occurrence: u32,
        scope_id: u32,
        expanded: u32,
        e: &Expr,
        scope: &Scope,
        shapes: &Shapes,
    ) {
        let id = infer(e, scope, shapes).map_or(FAILED, |t| self.ty(&t));
        let (kind, index) = match e {
            Expr::Ident(name, _) | Expr::Call(name, _, _) => scope
                .lookup(name)
                .map_or((NONE, NONE), |(r, _)| reference(r)),
            _ => (NONE, NONE),
        };
        let mut walk = Vec::new();
        let mut bytes = Vec::new();
        for sub in e.walk() {
            let (variant, s) = match sub {
                Expr::Ident(n, _) => (1, n.as_str()),
                Expr::Call(n, _, _) => (2, n.as_str()),
                _ => (0, ""),
            };
            walk.extend([
                variant,
                bytes.len().try_into().unwrap(),
                s.len().try_into().unwrap(),
            ]);
            bytes.extend_from_slice(s.as_bytes());
        }
        let mask = if let Expr::Call(name, _, _) = e {
            (shapes.fns.contains_key(name) as u32)
                | ((shapes.static_data.contains_key(name) as u32) << 1)
                | ((shapes.map.contains_key(name) as u32) << 2)
                | ((shapes.tagged_enums.contains_key(name) as u32) << 3)
                | ((exact_plan::Stdlib::from_name(name).is_some() as u32) << 4)
                | ((contract_syntax::scope::STATUS_CALLS.contains(&name.as_str()) as u32) << 5)
        } else {
            0
        };
        let span = self.spans.len().try_into().unwrap();
        self.spans.push(e.span());
        let meta = [occurrence, scope_id, expanded, span, id, kind, index, mask];
        self.entries.resize((self.header[5] as usize + 1) * 9, 0);
        let generation = self.header[0];
        assert_eq!(
            k::ct_publish_expression(
                &mut self.header,
                &mut self.entries,
                &self.types,
                generation,
                &meta,
                &walk,
                &bytes
            ),
            Ok(1)
        );
    }
    pub fn finish(&mut self, diagnostics: &[TypeError]) {
        let mut rows = Vec::new();
        for d in diagnostics {
            let s = d.span;
            rows.extend([
                self.name(d.id),
                self.name(&d.message),
                NONE,
                s.line,
                s.col,
                s.end_col,
                s.source_id,
            ]);
        }
        self.errors.resize(rows.len(), 0);
        let gen = self.header[0];
        assert_eq!(
            k::ct_publish_finish(&mut self.header, &mut self.errors, gen, &rows),
            Ok(1)
        );
    }
}

pub fn publish(
    result: &Result<Checked<'_>, Vec<TypeError>>,
    generation: u32,
    authored: u32,
    expanded: u32,
    directory: u32,
) -> Publication {
    match result {
        Ok(checked) => {
            let mut p = Publication::open(generation, authored, expanded, directory);
            let root = &checked.expanded.root;
            let scope = checked
                .types
                .component_scope(root, &checked.types.components[0]);
            let mut directory = super::scopes::Directory::open(generation);
            let root_scope = directory.component(&mut p, checked, 0, root);
            for (index, c) in checked.file.components.iter().enumerate().skip(1) {
                directory.component(&mut p, checked, index, c);
            }
            super::views::project(&mut p, &mut directory, checked, root_scope, &scope);
            p.directory = directory;
            p.finish(&[]);
            p
        }
        Err(errors) => {
            let mut p = Publication::open(generation, authored, NONE, NONE);
            p.finish(errors);
            p
        }
    }
}
