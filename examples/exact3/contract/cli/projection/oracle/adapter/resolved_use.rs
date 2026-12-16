#![allow(missing_docs, dead_code)]
use crate::SourceMap;
use contract_syntax::Span;
use exact_plan::*;
use ffi::*;
pub(crate) use projection::ffi;
use std::path::Path;

#[derive(Clone, Default)]
pub struct Frame {
    pub region: Option<u32>,
    pub item: Option<Value>,
    pub bound: Option<Value>,
}
#[derive(Clone, Copy)]
pub struct EnclosingArm {
    pub id: ArmsId,
    pub use_id: Option<ComponentUsesId>,
}
pub struct UseViews<'p> {
    plan: &'p Plan,
    pub(crate) words: Vec<u32>,
    pub(crate) bytes: Vec<u8>,
}
pub struct ResolvedNode<'a, 'p> {
    views: &'a UseViews<'p>,
    pub node: NodesId,
    pub use_id: Option<ComponentUsesId>,
    pub(crate) raw: Vec<u32>,
    arms: Vec<EnclosingArm>,
}

const ABSENT: u32 = u32::MAX;
fn call(id: u32) -> Option<ComponentUsesId> {
    (id != ABSENT).then_some(ComponentUsesId(id))
}
fn word(len: usize) -> u32 {
    len.try_into().unwrap()
}

impl<'p> UseViews<'p> {
    pub fn new(plan: &'p Plan) -> Self {
        let mut p = vec![0; 12];
        let mut bytes = plan.code.to_vec();
        macro_rules! table {
            ($n:literal, $r:ident in $rows:expr => $data:expr) => {{
                p[$n] = word(p.len());
                for $r in $rows.iter() {
                    p.extend($data)
                }
            }};
        }
        table!(0,r in plan.nodes=>[r.parent.map_or(ABSENT,|i|i.0),r.arm.map_or(ABSENT,|i|i.0),r.bindings.start,r.bindings.len]);
        table!(1,r in plan.arms=>[r.region.0]);
        table!(2,r in plan.regions=>[r.parent.map_or(ABSENT,|i|i.0),r.arm.map_or(ABSENT,|i|i.0),r.kind as u32,r.subject.offset,r.subject.len]);
        table!(3,r in plan.component_defs=>[r.arm.0,r.props.start,r.props.len]);
        table!(4,r in plan.component_uses=>[r.def.0,r.parent.map_or(ABSENT,|i|i.0),r.arm.map_or(ABSENT,|i|i.0),r.args.start]);
        table!(5,r in plan.component_use_frames=>[r.slot_arm.map_or(ABSENT,|i|i.0)]);
        table!(6,r in plan.bindings=>[r.kind as u32,r.id.into(),r.expr.offset,r.expr.len]);
        table!(7,r in plan.derives=>[r.name.0,r.owner.map_or(ABSENT,|i|i.0),r.body.offset,r.body.len,r.unsettled as u32]);
        table!(8,r in plan.args=>[r.expr.offset,r.expr.len]);
        p[9] = word(p.len());
        for text in plan.strings.iter() {
            p.extend([word(bytes.len()), word(text.len())]);
            bytes.extend_from_slice(text.as_bytes());
        }
        table!(10,r in plan.types=>[r.fields.len]);
        p[11] = word(p.len());
        assert_eq!(cli_use_views_new(&p), Ok(1));
        Self {
            plan,
            words: p,
            bytes,
        }
    }

    fn output(&self, f: impl Fn(&mut [u32]) -> Result<i64, LaserError>) -> Vec<u32> {
        let mut dst = vec![0; 32];
        loop {
            let n = f(&mut dst).unwrap();
            if n == -1 {
                dst.resize(dst.len().checked_mul(2).unwrap(), 0);
                continue;
            }
            assert!(n >= 0 && n as usize <= dst.len());
            dst.truncate(n as usize);
            return dst;
        }
    }

    fn unpack<'a>(&'a self, row: &[u32]) -> ResolvedNode<'a, 'p> {
        let n = cli_resolved_node_arms(row).unwrap();
        let raw = row[..3 + 2 * n as usize].to_vec();
        let arms = raw[3..]
            .chunks_exact(2)
            .map(|a| EnclosingArm {
                id: ArmsId(a[0]),
                use_id: call(a[1]),
            })
            .collect();
        ResolvedNode {
            views: self,
            node: NodesId(row[0]),
            use_id: call(row[1]),
            raw,
            arms,
        }
    }

    pub fn resolve(
        &self,
        node: NodesId,
        use_id: Option<ComponentUsesId>,
    ) -> Option<ResolvedNode<'_, 'p>> {
        let dst = self.output(|d| {
            cli_use_views_resolve(&self.words, node.0, use_id.map_or(ABSENT, |i| i.0), d)
        });
        (!dst.is_empty()).then(|| self.unpack(&dst))
    }

    pub fn nodes(&self) -> impl Iterator<Item = ResolvedNode<'_, 'p>> {
        let dst = self.output(|d| cli_use_views_nodes(&self.words, d));
        let mut pos = 0;
        std::iter::from_fn(move || {
            if pos == dst.len() {
                return None;
            }
            let n = self.unpack(&dst[pos..]);
            pos += n.raw.len();
            Some(n)
        })
    }
}

impl<'p> ResolvedNode<'_, 'p> {
    pub fn arms(&self) -> &[EnclosingArm] {
        &self.arms
    }
    pub fn use_source<'m>(&self, map: &'m SourceMap) -> Option<(&'m Path, (Span, Span))> {
        let id =
            cli_resolved_node_use_source(self.raw[1], word(self.views.plan.component_uses.len()))
                .unwrap();
        map.component_use(call(id)?)
    }
    pub fn bindings(&self) -> impl Iterator<Item = BindingsRow> + use<'p> {
        let p = self.views.plan;
        let range = cli_resolved_node_bindings(&self.views.words, self.node.0).unwrap();
        (0..(range >> 32) as u32).map(move |i| p.binding(BindingsId(range as u32 + i)))
    }
    pub fn id_binding(&self) -> Option<BindingsRow> {
        let id = cli_resolved_node_id_binding(&self.views.words, self.node.0).unwrap();
        (id != ABSENT).then(|| self.views.plan.binding(BindingsId(id)))
    }
    fn read_arg(
        &self,
        f: impl FnOnce(&mut [u32]) -> Result<i64, LaserError>,
    ) -> Option<(&'p str, Code)> {
        let mut d = [0; 4];
        let n = f(&mut d).unwrap();
        if n == 0 {
            return None;
        }
        assert_eq!(n, 4);
        let v = self.views;
        let i = v.words[9] as usize;
        let strings = &v.words[i..v.words[10] as usize];
        let end = d[0] + d[1];
        let id = strings
            .chunks_exact(2)
            .position(|x| x[0] <= d[0] && x[0] + x[1] == end)
            .unwrap();
        let name = v.plan.str(StrId(word(id)));
        Some((
            &name[name.len() - d[1] as usize..],
            Code {
                offset: d[2],
                len: d[3],
            },
        ))
    }
    pub fn argument(&self, derive: u32) -> Option<(&'p str, Code)> {
        let v = self.views;
        self.read_arg(|d| cli_resolved_node_argument(&v.words, &v.bytes, self.raw[1], derive, d))
    }
    pub fn argument_alias(&self, code: Code) -> Option<(&'p str, Code)> {
        let v = self.views;
        self.read_arg(|d| {
            cli_resolved_node_argument_alias(
                &v.words,
                &v.bytes,
                &self.raw,
                code.offset,
                code.len,
                d,
            )
        })
    }
    pub fn argument_alias_in(&self, code: Code, arm: Option<ArmsId>) -> Option<(&'p str, Code)> {
        let v = self.views;
        self.read_arg(|d| {
            cli_resolved_node_argument_alias_in(
                &v.words,
                &v.bytes,
                self.raw[1],
                code.offset,
                code.len,
                arm.map_or(ABSENT, |i| i.0),
                d,
            )
        })
    }
    pub fn caller_frames<'f>(&self, frames: &'f [Frame]) -> Option<&'f [Frame]> {
        let regions: Vec<_> = frames.iter().map(|f| f.region.unwrap_or(ABSENT)).collect();
        let n = cli_resolved_node_caller_frames(&self.views.words, self.raw[1], &regions).unwrap();
        frames.get(..n as usize)
    }
    fn read_value(&self, code: Option<Code>) -> Option<Value> {
        let v = self.views;
        let mut size = 128;
        loop {
            let mut steps = vec![0; size];
            let mut mem = vec![0; size];
            let mut h = vec![0; size];
            let r = match code {
                Some(c) => cli_resolved_node_literal_value(
                    &v.words, &v.bytes, &self.raw, c.offset, c.len, &mut steps, &mut mem, &mut h,
                ),
                None => cli_resolved_node_test_id(
                    &v.words, &v.bytes, &self.raw, &mut steps, &mut mem, &mut h,
                ),
            }
            .unwrap();
            if r == 0 {
                return None;
            }
            if r == u64::MAX {
                size = size.checked_mul(2).unwrap();
                continue;
            }
            let i = r as u32 as usize;
            let mut reader = exact_plan::bytes::Reader::new(&h[i..i + (r >> 32) as usize]);
            let value = unpack(&mut reader);
            assert!(reader.is_empty());
            return Some(value);
        }
    }
    pub fn literal_value(&self, code: Code) -> Option<Value> {
        self.read_value(Some(code))
    }
    pub fn test_id(&self) -> Option<String> {
        self.read_value(None)
            .map(|v| v.as_str().unwrap().to_owned())
    }
}

// Value::from_bytes applies the data admission policy, which rejects
// infinities even though the evaluator may return IEEE arithmetic results.
// Here the bytes are already checked and belong to the K return value.
fn unpack(r: &mut exact_plan::bytes::Reader<'_>) -> Value {
    match r.u8().unwrap() {
        0 => Value::Number(r.f64().unwrap()),
        1 => Value::Bool(r.u8().unwrap() != 0),
        2 => Value::str(r.str().unwrap()),
        3 => Value::Unit,
        4 => Value::NONE,
        5 => Value::some(unpack(r)),
        tag @ (6 | 7) => {
            let items = (0..r.u32().unwrap()).map(|_| unpack(r)).collect();
            if tag == 6 {
                Value::list(items)
            } else {
                Value::record(items)
            }
        }
        _ => panic!("invalid K value tag"),
    }
}
