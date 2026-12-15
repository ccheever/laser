mod fixes;
mod heap;
#[path = "bindings.rs"]
mod k;
mod wire;
use exact_location::{Reason, Refusal};
use exact_plan::{Plan, Value};
pub use exact_route::{
    active_split_layout, compute_column_rects, encode_uri_component, open,
    project_stacks_for_viewport, replace_entity, reset, top, ActiveSplitLayout, ColumnRect, Entry,
    HingeRect, Router, SplitSpec, StackPresentation, Table, ViewportGeometry, WidthClass,
    PLACEHOLDER_VISIT_BIT,
};
use exact_route::{loc::WindowPolicy, Tab};
use heap::Heap;
use std::cell::RefCell;
use wire::Wire;
fn bytes(data: &[u32]) -> String {
    String::from_utf8(data.iter().map(|&x| x as u8).collect()).unwrap()
}
fn limit(_: &str) -> Refusal {
    Refusal {
        reason: Reason::Limit,
        detail: wire::LIMIT.into(),
        fix: "shorten the route data",
    }
}
fn resolve(plan: &Wire, raw: &str, op: u32, origin: &str) -> Result<Option<String>, Refusal> {
    wire::width(raw.len()).map_err(limit)?;
    wire::width(origin.len()).map_err(limit)?;
    let size = plan.0.len() + 4096 + raw.len() * 16;
    wire::width(size).map_err(limit)?;
    let mut a = vec![0; size];
    loop {
        let value =
            k::cr_canonical(&plan.0, raw.as_bytes(), op, origin.as_bytes(), &mut a).unwrap();
        if a[1] != 0 {
            wire::width(a.len() * 2).map_err(limit)?;
            a.resize(a.len() * 2, 0);
            continue;
        }
        let text = |p: u32| {
            let i = p as usize;
            bytes(&a[i + 1..i + 1 + a[i] as usize])
        };
        use Reason::*;
        if a[2] == 0 {
            return Ok((value != 0 && op != 3).then(|| text(value)));
        }
        let reason = [
            Table,
            Syntax,
            Escape,
            Utf8,
            UnknownRoute,
            UnknownParameter,
            Duplicate,
            Missing,
            Type,
            Placement,
            Limit,
        ][a[2] as usize - 1]
            .clone();
        let fix = text(a[4]);
        return Err(Refusal {
            reason,
            detail: text(a[3]),
            fix: fixes::LITERALS
                .iter()
                .copied()
                .find(|s| *s == fix)
                .unwrap_or_else(|| panic!("unmapped fix {fix}")),
        });
    }
}
pub fn web_entry_url(p: &Plan, raw: &str) -> Result<String, Refusal> {
    resolve(&Wire::plan(p).map_err(limit)?, raw, 1, "").map(Option::unwrap)
}
pub fn canonical_url(p: &Plan, raw: Option<&str>) -> Result<String, Refusal> {
    resolve(
        &Wire::plan(p).map_err(limit)?,
        raw.unwrap_or(""),
        if raw.is_none() { 2 } else { 0 },
        "",
    )
    .map(Option::unwrap)
}
pub fn check_open_patterns(p: &Plan) -> Result<(), Refusal> {
    resolve(&Wire::plan(p).map_err(limit)?, "", 3, "").map(|_| ())
}
pub struct Routes {
    pub table: Table,
    wire: Wire,
    heap: Heap,
    presentations: Vec<StackPresentation>,
    splits: Vec<SplitSpec>,
    windows: Vec<WindowPolicy>,
    detents: Vec<String>,
    identity: Vec<String>,
    refused: Option<String>,
    rooted: bool,
    slot: RefCell<[u32; 3]>,
    last: RefCell<Option<Read>>,
}
struct Read {
    key: Value,
    region: Heap,
    spelling: Option<String>,
}
pub struct Selected<'a> {
    before: u32,
    stack: &'a [Value],
}
impl<'a> Selected<'a> {
    pub fn over(&self, order: u32) -> Option<impl Iterator<Item = u64> + 'a> {
        let mut temp = Heap(vec![0; 16]);
        let items = self.stack.iter().map(|v| temp.input(v)).collect::<Vec<_>>();
        let stack = temp.node(2, &items);
        let (h, result) = temp.run(6, stack, self.before, order.into());
        (result != 0).then(|| ids(&h, result).into_iter())
    }
}
fn ids(h: &Heap, v: u32) -> Vec<u64> {
    h.list(v).iter().map(|&n| h.num(n)).collect()
}
impl Routes {
    pub fn new(p: &Plan) -> Result<Self, String> {
        let wire = Wire::plan(p)?;
        let (h, err) = Heap(Vec::new()).work(|h| k::cr_new(&wire.0, h).unwrap());
        if err != 0 {
            return Err(h.text(err));
        }
        let table = h.table();
        let mut presentations = Vec::new();
        let mut windows = Vec::new();
        let mut detents = Vec::new();
        for row in h.list(h.0[10]).chunks_exact(3) {
            use StackPresentation::*;
            presentations.push([Push, Sheet, FullScreen, ModalOnCompact][row[0] as usize]);
            windows.push(WindowPolicy::from_u32(row[1]));
            detents.push(h.text(row[2]));
        }
        let splits = h
            .list(h.0[11])
            .chunks_exact(3)
            .map(|x| SplitSpec {
                route: x[0] as usize,
                width: x[1],
                min_width: x[2],
            })
            .collect();
        let identity = h.list(h.0[9]).iter().map(|&v| h.text(v)).collect();
        Ok(Self {
            table,
            wire,
            heap: h,
            presentations,
            windows,
            detents,
            splits,
            identity,
            rooted: false,
            refused: None,
            slot: RefCell::new([0; 3]),
            last: RefCell::new(None),
        })
    }
    pub fn presentations(&self) -> &[StackPresentation] {
        &self.presentations
    }
    pub fn splits(&self) -> &[SplitSpec] {
        &self.splits
    }
    pub fn window_policies(&self) -> &[WindowPolicy] {
        &self.windows
    }
    pub fn identity_queries(&self) -> &[String] {
        &self.identity
    }
    pub fn detents(&self, i: usize) -> &str {
        self.detents.get(i).map_or("", String::as_str)
    }
    pub fn canonical_url(&self, raw: &str) -> Result<String, String> {
        resolve(&self.wire.current(&self.table)?, raw, 0, "")
            .map(Option::unwrap)
            .map_err(|e| e.to_string())
    }
    pub fn entity_key(
        &self,
        raw: &str,
        reuse: Option<bool>,
        origin: Option<&str>,
    ) -> Result<Option<String>, String> {
        resolve(
            &self.wire.current(&self.table)?,
            raw,
            match reuse {
                None => 4,
                Some(true) => 5,
                Some(false) => 6,
            },
            origin.unwrap_or(""),
        )
        .map_err(|e| e.to_string())
    }
    pub fn resolve_redirect(&self, raw: &str) -> String {
        self.wire
            .current(&self.table)
            .ok()
            .and_then(|w| resolve(&w, raw, 7, "").ok().flatten())
            .unwrap_or_else(|| raw.to_owned())
    }
    fn current(&self) -> Result<Heap, &'static str> {
        let plan = self.wire.current(&self.table)?;
        Ok(self.heap.work(|h| k::cr_table(&plan.0, h).unwrap()).0)
    }
    fn open(&self, raw: &str, rooted: bool, boot: bool) -> Result<(Value, Option<String>), String> {
        let s = self.resolve_redirect(raw);
        let fallback = if boot {
            self.resolve_redirect("/")
        } else {
            String::new()
        };
        wire::width(s.len())?;
        let (h, v) = self.current()?.work(|h| {
            k::cr_launch(
                s.as_bytes(),
                fallback.as_bytes(),
                rooted as u32,
                boot as u32,
                h,
            )
            .unwrap()
        });
        if v == 0 {
            return Err(h.text(h.0[7]));
        }
        Ok((h.value(v), (h.0[12] != 0).then(|| h.text(h.0[12]))))
    }
    fn start(p: &Plan, raw: &str, rooted: bool) -> Result<(Self, Value), String> {
        let mut r = Self::new(p)?;
        r.rooted = rooted;
        let (v, refused) = r.open(raw, rooted, true)?;
        r.refused = refused;
        Ok((r, v))
    }
    pub fn from_launch(p: &Plan, raw: &str) -> Result<(Self, Value), String> {
        Self::start(p, raw, false)
    }
    pub fn from_launch_rooted(p: &Plan, raw: &str) -> Result<(Self, Value), String> {
        Self::start(p, raw, true)
    }
    pub fn launch_refusal(&self) -> Option<&str> {
        self.refused.as_deref()
    }
    pub fn launch(&self, raw: &str) -> Result<Value, String> {
        self.open(raw, false, false).map(|x| x.0)
    }
    pub fn launch_rooted(&self, raw: &str) -> Result<Value, String> {
        self.open(raw, true, false).map(|x| x.0)
    }
    pub fn value(&self, r: &Router) -> Value {
        let mut heap = self.heap.clone();
        let v = heap.router(r);
        let (h, a) = heap.run(1, v, 0, 0);
        h.value(a)
    }
    pub fn entry_value(&self, e: &Entry) -> Value {
        let mut heap = self.heap.clone();
        let v = heap.entry(e);
        let (h, a) = heap.run(0, v, 0, 0);
        h.value(a)
    }
    fn run(&self, v: &Value, op: u32, arg: u32, id: u64) -> (Heap, u32) {
        let Ok(mut heap) = self.current() else {
            return (Heap(vec![0; 16]), 0);
        };
        let value = heap.input(v);
        heap.run(op, value, arg, id)
    }
    pub fn entry(&self, v: &Value) -> Option<Entry> {
        let (h, a) = self.run(v, 2, 0, 0);
        (a != 0).then(|| h.read_entry(a))
    }
    fn cache(&self, v: &Value, action: u32, router: u32) -> u32 {
        let last = self.last.borrow();
        let same = matches!((v,&*last),(Value::Record(a),Some(Read{key:Value::Record(b),..})) if exact_plan::Items::ptr_eq(a,b));
        k::cr_cache(
            matches!(v, Value::Record(_)) as u32,
            same as u32,
            action,
            router,
            &mut *self.slot.borrow_mut(),
        )
        .unwrap()
    }
    pub fn router(&self, v: &Value) -> Option<Router> {
        if self.cache(v, 0, 0) == 1 {
            let offset = self.slot.borrow()[1];
            return (offset != 0).then(|| {
                self.last
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .region
                    .read_router(offset)
            });
        }
        let (h, a) = self.run(v, 3, self.rooted as u32, 0);
        let router = (a != 0).then(|| h.read_router(a));
        if self.cache(v, 1, a) == 2 {
            self.last.replace(Some(Read {
                key: v.clone(),
                region: h,
                spelling: None,
            }));
        }
        router
    }
    pub fn spelled(
        &self,
        v: &Value,
        spell: impl FnOnce(&Router) -> Option<String>,
    ) -> Option<Option<String>> {
        let router = self.router(v)?;
        if self.cache(v, 2, 0) == 1 {
            return Some(self.last.borrow().as_ref()?.spelling.clone());
        }
        let s = spell(&router);
        if self.cache(v, 3, 0) == 1 {
            self.last.borrow_mut().as_mut()?.spelling = s.clone();
        }
        Some(s)
    }
    pub fn selected<'a>(&self, v: &'a Value, read: impl Fn()) -> Option<Selected<'a>> {
        let (h, a) = self.run(v, 4, 0, 0);
        for _ in 0..h.0[15] {
            read()
        }
        if a == 0 {
            return None;
        }
        let Value::Record(r) = v else { unreachable!() };
        let Value::List(t) = &r[1] else {
            unreachable!()
        };
        let Value::Record(tab) = &t[h.0[13] as usize] else {
            unreachable!()
        };
        let Value::List(stack) = &tab[1] else {
            unreachable!()
        };
        Some(Selected {
            before: h.0[14],
            stack,
        })
    }
    pub fn tab_return(&self, v: &Value) -> Option<(u64, &str)> {
        let (h, a) = self.run(v, 5, self.rooted as u32, 0);
        (a != 0).then(|| (h.num(a), self.table.routes[h.0[13] as usize].name.as_str()))
    }
    pub fn back_top_visit(&self, v: &Value) -> Option<u64> {
        self.back_popped_visits(v, None).first().copied()
    }
    pub fn back_popped_visits(&self, v: &Value, root: Option<u64>) -> Vec<u64> {
        let (h, a) = self.run(v, 7, root.is_some() as u32, root.unwrap_or_default());
        ids(&h, a)
    }
}
