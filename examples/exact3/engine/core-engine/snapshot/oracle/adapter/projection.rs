use snapshot_abi::mount::host::{Error as StorageError, Session as ProjectionSession};
use std::cell::OnceCell;

type Frames<'a> = Option<(&'a Projection, u32)>;
type Active = (RegionsId, usize, Option<ComponentUsesId>);
type Build<T> = Result<T, String>;

fn storage<T>(result: Result<T, StorageError>) -> Build<T> {
    result.map_err(|e| format!("snapshot storage: {e:?}"))
}
fn accepted(result: Result<bool, StorageError>) -> Build<()> {
    storage(result)?
        .then_some(())
        .ok_or_else(|| "snapshot write refused".into())
}
fn handle(result: Result<u32, StorageError>) -> Build<u32> {
    let h = storage(result)?;
    if h == 0 {
        Err("snapshot allocation refused".into())
    } else {
        Ok(h)
    }
}
// The ABI admits u32 lengths. A geometric request can exceed the
// binding before the actual output does. Try the final partial growth.
pub(super) fn loan_capacity(n: usize, extra: usize) -> usize {
    n.saturating_mul(2).saturating_add(extra).min(u32::MAX as usize)
}

pub(super) fn grow_loan(n: usize, extra: usize) -> usize {
    let next = loan_capacity(n, extra).max(8);
    assert!(next > n, "snapshot output exceeds the K slice domain");
    next
}

fn word(n: usize) -> Build<u32> {
    n.try_into().map_err(|_| "snapshot handle overflow".into())
}
fn lend<T>(pool: &mut Vec<T>, v: T) -> Build<u32> {
    pool.push(v);
    word(pool.len())
}

// Typed payloads outlive their K handles. Borrowed Rust results are
// materialized on demand, only once the K tables are immutable.
pub(super) struct Projection {
    k: Rc<RefCell<ProjectionSession>>,
    values: Vec<Value>,
    codes: Vec<Code>,
    strings: Vec<String>,
    lists: OnceCell<Vec<OnceCell<Option<SsrCollection>>>>,
    active: OnceCell<BTreeSet<Active>>,
    borrowed: OnceCell<Vec<(NodesId, Rc<[DevFrame]>)>>,
}
pub(crate) struct DevFrame(u32);

impl Projection {
    fn new(eval: &EvalState) -> Build<Self> {
        // ce_builder_new borrows evaluation 1 from this same owner.
        // Drop the loan before any expression can call back into Scope.
        accepted(eval.k.borrow_mut().begin(0))?;
        Ok(Self {
            k: Rc::clone(&eval.k),
            values: vec![],
            codes: vec![],
            strings: vec![],
            lists: OnceCell::new(),
            active: OnceCell::new(),
            borrowed: OnceCell::new(),
        })
    }
    fn frame(
        &mut self,
        prev: u32,
        tag: u32,
        region: u32,
        pos: usize,
        value: Option<Value>,
        key: Option<(String, Value)>,
        def: u32,
        caller: u32,
    ) -> Build<u32> {
        let v = value
            .map(|v| lend(&mut self.values, v))
            .transpose()?
            .unwrap_or(0);
        let (text, typed) = match key {
            Some((s, v)) => (lend(&mut self.strings, s)?, lend(&mut self.values, v)?),
            None => (0, 0),
        };
        handle(self.k.borrow_mut().push_frame(
            0,
            prev,
            tag,
            region,
            word(pos)?,
            v,
            text,
            typed,
            def,
            caller,
        ))
    }
    fn bind(&mut self, leaf: u32, kind: u32, key: u32, value: Value) -> Build<()> {
        let h = lend(&mut self.values, value)?;
        accepted(self.k.borrow_mut().bind(0, leaf, kind, key, h))
    }
    fn code(&mut self, leaf: u32, key: u32, code: Code) -> Build<()> {
        let h = lend(&mut self.codes, code)?;
        accepted(self.k.borrow_mut().bind(0, leaf, 5, key, h))
    }
    fn activate(
        &mut self,
        region: RegionsId,
        arm: usize,
        caller: Option<ComponentUsesId>,
    ) -> Build<()> {
        handle(self.k.borrow_mut().activate(
            0,
            region.0,
            arm as u64,
            caller.is_some() as u32,
            caller.map_or(0, |id| id.0),
        ))?;
        Ok(())
    }
    fn note(&mut self, text: String) -> Build<()> {
        let h = lend(&mut self.strings, text)?;
        accepted(self.k.borrow_mut().note(0, h))
    }
    fn put_token(
        &mut self,
        id: u32,
        style: StyleId,
        names: Vec<String>,
        text: String,
    ) -> Build<()> {
        let labels = names
            .into_iter()
            .map(|n| lend(&mut self.strings, n))
            .collect::<Build<Vec<_>>>()?;
        let h = lend(&mut self.strings, text)?;
        accepted(self.k.borrow_mut().put_token(0, id, style as u32, h, &labels))
    }
    fn view(&self, id: u32) -> Option<[u32; 7]> {
        let mut v = [0; 7];
        self.k
            .borrow_mut()
            .view(0, id, &mut v)
            .unwrap()
            .then_some(v)
    }
    fn count(&self) -> u32 {
        self.k.borrow_mut().view_count(0).unwrap()
    }
    fn resolve(&self, node: Node) -> Option<u32> {
        let id = self.k.borrow_mut().resolve(0, node).unwrap();
        (id != 0).then_some(id)
    }
    fn reverse(&self, view: ViewId, strict: bool) -> Option<Node> {
        self.k
            .borrow_mut()
            .reverse(0, view, strict)
            .unwrap()
            .try_into()
            .ok()
    }
    fn token(&self, link: u32) -> Option<[u32; 5]> {
        let mut token = [0; 5];
        self.k
            .borrow_mut()
            .token(0, link, &mut token)
            .unwrap()
            .then_some(token)
    }
    fn text(&self, h: u32) -> &str {
        &self.strings[h as usize - 1]
    }
    fn tokens(&self, id: ViewId, style: StyleId) -> Option<(Vec<String>, String)> {
        let link = self.k.borrow_mut().find_token(0, id, style as u32).unwrap();
        let [_, first, count, text, _] = self.token(link)?;
        let names = (first..first + count)
            .map(|i| {
                self.text(self.k.borrow_mut().label(0, i).unwrap())
                    .to_owned()
            })
            .collect();
        Some((names, self.text(text).to_owned()))
    }
    fn collection(&self, id: ViewId) -> Option<&SsrCollection> {
        let cell = self
            .lists
            .get_or_init(|| (0..self.count()).map(|_| OnceCell::new()).collect())
            .get(id.checked_sub(1)? as usize)?;
        cell.get_or_init(|| {
            let [_, _, _, _, list, count, mut link] = self.view(id)?;
            if list == 0 {
                return None;
            }
            let mut rows = vec![];
            while link != 0 {
                let mut row = [0; 3];
                assert!(self.k.borrow_mut().list_next(0, link, &mut row).unwrap());
                rows.push(SsrCollectionRow {
                    index: row[0] as usize,
                    root: row[1],
                });
                link = row[2];
            }
            Some(SsrCollection {
                count: count as usize,
                rows,
            })
        })
        .as_ref()
    }
    fn active(&self) -> &BTreeSet<Active> {
        self.active.get_or_init(|| {
            let mut k = self.k.borrow_mut();
            (0..k.region_count(0).unwrap())
                .map(|i| {
                    let mut r = [0; 4];
                    assert!(k.region_at(0, i, &mut r).unwrap());
                    (
                        RegionsId(r[0] as u32),
                        r[1] as usize,
                        (r[2] != 0).then(|| ComponentUsesId(r[3] as u32)),
                    )
                })
                .collect()
        })
    }
    fn path(&self, leaf: u32, rendered: bool) -> Vec<u32> {
        let mut k = self.k.borrow_mut();
        let n = k.branch_depth(0, leaf).unwrap() as usize;
        let mut steps = vec![0; 3 * n];
        let count = k
            .path(
                0,
                leaf,
                rendered,
                &mut vec![0; 7 * n],
                &mut vec![0; n],
                &mut steps,
            )
            .unwrap();
        assert!(count >= 0);
        steps.truncate(count as usize * 3);
        steps
    }
    fn frames(&self, id: u32) -> Frames<'_> {
        let leaf = self[&id].1.last()?.0;
        Some((self, leaf))
    }
}

// Reify a stable reference for each distinct K leaf. Only the handle
// crosses here. All ancestry and payload selection stay in CeSnapshotMount.
impl std::ops::Index<&ViewId> for Projection {
    type Output = (NodesId, Rc<[DevFrame]>);
    fn index(&self, id: &ViewId) -> &Self::Output {
        let views = self.borrowed.get_or_init(|| {
            let count = self.k.borrow_mut().frame_count(0).unwrap();
            let leaves: Vec<OnceCell<Rc<[DevFrame]>>> =
                (0..=count).map(|_| OnceCell::new()).collect();
            (1..=self.count())
                .map(|id| {
                    let [node, leaf, ..] = self.view(id).unwrap();
                    let frame = leaves[leaf as usize].get_or_init(|| {
                        if leaf == 0 {
                            Rc::from([])
                        } else {
                            Rc::from([DevFrame(leaf)])
                        }
                    });
                    (NodesId(node), frame.clone())
                })
                .collect()
        });
        &views[*id as usize - 1]
    }
}
