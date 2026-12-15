use crate::storage::RecordLoan;
use col_boundary as k;
fn open(e: &Edge) -> bool {
    matches!(e.state, EdgeState::Filling | EdgeState::Loaded)
}
fn forward(d: &Demand) -> bool {
    k::col_run_forward(d.velocity_rows_per_second.to_bits()).unwrap()
}
#[derive(Default)]
pub(super) struct HeldBuffer {
    loan: RecordLoan,
    heap: Vec<u64>,
    bytes: Vec<u8>,
}
impl Held {
    pub fn new(
        key: Vec<u8>,
        record: PrimaryRecord,
        scratch: &mut HeldBuffer,
    ) -> Result<Self, Refusal> {
        let HeldBuffer {
            loan: l,
            heap: h,
            bytes: buffer,
        } = scratch;
        l.load(&record);
        h.resize(128 + 4 * l.meta.len() + l.bytes.len() / 8, 0);
        buffer.resize(64 + l.meta.len() * 8 + l.bytes.len(), 0);
        let n = k::col_held_size(&l.meta, &l.bytes, h, buffer).unwrap();
        if n == 0 {
            return Err(Refusal::DamagedStore);
        }
        Ok(Self {
            key,
            generation: record.generation,
            value: Presented {
                at: Located {
                    identity: record.identity,
                    position: record.position,
                },
                row: record.body,
            },
            apart: record.apart,
            bytes: n as usize,
        })
    }
}
fn edge_parts(e: &Edge) -> (u32, u32, Option<&Position>) {
    let state = match e.state {
        EdgeState::Loaded => 0,
        EdgeState::Filling => 1,
        EdgeState::Loading => 2,
        EdgeState::Hole => 3,
        EdgeState::End => 4,
    };
    match &e.cut {
        Cut::Low => (state, 0, None),
        Cut::Before(p) => (state, 1, Some(p)),
        Cut::After(p) => (state, 2, Some(p)),
        Cut::High => (state, 3, None),
    }
}
fn same_edge(a: &Edge, b: &Edge) -> bool {
    let (x, m, p) = edge_parts(a);
    let (y, n, q) = edge_parts(b);
    k::col_run_pair(
        x,
        y,
        m,
        n,
        match (p, q) {
            (Some(p), Some(q)) => {
                super::change::equal(&p.order, &q.order) && super::change::equal(&p.key, &q.key)
            }
            _ => true,
        },
    )
    .unwrap()
}
fn walk(rows: &Rows, needle: Option<&Identity>, other: Option<&Rows>) -> Option<usize> {
    let mut a = rows.values();
    let mut b = other.map(|r| r.values());
    let mut slot = [0];
    let mut reply = false;
    let mut equal = false;
    loop {
        match k::col_run_walk(
            &mut slot,
            rows.len().try_into().unwrap(),
            needle.is_some(),
            reply,
            equal,
        )
        .unwrap()
        {
            1 => {
                let x = a.next().unwrap();
                equal = match needle {
                    Some(id) => super::same_identity(&x.value.at.identity, id),
                    None => {
                        let y = b.as_mut().unwrap().next().unwrap();
                        let p = &x.value.row;
                        let q = &y.value.row;
                        Arc::ptr_eq(x, y)
                            || k::col_run_pair(
                                p.shape,
                                q.shape,
                                p.version,
                                q.version,
                                super::same_location(&x.value.at, &y.value.at)
                                    && super::change::equal(&p.fields, &q.fields),
                            )
                            .unwrap()
                    }
                };
                reply = true;
            }
            2 => return Some(slot[0] as usize),
            3 => return None,
            _ => unreachable!(),
        }
    }
}
impl View {
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &Presented> {
        self.rows.values().map(|r| &r.value)
    }
    pub(super) fn same(&self, v: &Self) -> bool {
        if !k::col_run_equal(
            match (&self.anchor, &v.anchor) {
                (Some(a), Some(b)) => super::same_location(a, b),
                (None, None) => true,
                _ => false,
            },
            same_edge(&self.low, &v.low),
            same_edge(&self.high, &v.high),
            u32::try_from(self.rows.len()).expect("collection ABI range"),
            u32::try_from(v.rows.len()).expect("collection ABI range"),
        )
        .unwrap()
        {
            return false;
        }
        walk(&self.rows, None, Some(&v.rows)).is_none()
    }
    pub(super) fn reuse(&self, d: &Demand) -> Option<Self> {
        let Anchor::At(at) = &d.anchor else {
            return None;
        };
        let i = walk(&self.rows, Some(&at.identity), None)?;
        let r = self.rows.values().nth(i).unwrap();
        k::col_run_reuse(
            u32::try_from(self.rows.len()).expect("collection ABI range"),
            u32::try_from(i).expect("collection ABI range"),
            d.before,
            d.after,
            self.forward,
            forward(d),
            open(&self.low),
            open(&self.high),
        )
        .unwrap()
        .then(|| Self {
            anchor: Some(r.value.at.clone()),
            limited: true,
            ..self.clone()
        })
    }
}
type Slot = (Vec<u8>, u64);
fn near(p: &[u8], direction: bool) -> Vec<u8> {
    let mut v = p.to_vec();
    assert!(k::col_run_near(&mut v, direction).unwrap());
    v
}
fn anchor(a: &Anchor) -> u32 {
    match a {
        Anchor::Start => 0,
        Anchor::End => 1,
        Anchor::At(_) => 2,
    }
}
fn local(
    reader: &Reader<'_, '_, impl Store>,
    d: &Demand,
    v: &View,
    rows: &Rows,
) -> Result<Option<Slot>, Refusal> {
    let mut cut = vec![];
    let mut lo = vec![];
    let mut hi = vec![];
    let n = rows.len();
    let mut id = n;
    let mut lower = n;
    if let Anchor::At(at) = &d.anchor {
        cut = reader.position(&at.position)?;
        lo = reader.cut(&v.low.cut)?;
        hi = reader.cut(&v.high.cut)?;
        id = walk(rows, Some(&at.identity), None).unwrap_or(n);
        lower = rows.range((Bound::Unbounded, Bound::Excluded(&cut))).len();
    }
    let slot = k::col_run_local(
        anchor(&d.anchor),
        u32::try_from(n).expect("collection ABI range"),
        u32::try_from(id).expect("collection ABI range"),
        u32::try_from(lower).expect("collection ABI range"),
        v.low.state == EdgeState::End,
        v.high.state == EdgeState::End,
        &lo,
        &cut,
        &hi,
    )
    .unwrap();
    Ok(slot
        .checked_sub(1)
        .and_then(|i| rows.iter().nth(i as usize))
        .map(|(p, r)| (p.clone(), r.generation)))
}
fn seek(
    reader: &Reader<'_, '_, impl Store>,
    at: Vec<u8>,
    mut dir: bool,
    mut fallback: bool,
) -> Result<Result<Slot, Option<Edge>>, Refusal> {
    loop {
        let side = reader.scan(at.clone(), dir, 1)?;
        match k::col_run_seek(
            !side.positions.is_empty(),
            side.stop
                .as_ref()
                .is_some_and(|e| e.state != EdgeState::End),
            fallback,
        )
        .unwrap()
        {
            1 => return Ok(Ok(side.positions.into_iter().next().unwrap())),
            2 => return Ok(Err(side.stop)),
            3 => {
                dir = false;
                fallback = false
            }
            _ => return Ok(Err(None)),
        }
    }
}
fn center(
    reader: &Reader<'_, '_, impl Store>,
    d: &Demand,
    local: Option<Slot>,
    rows: &mut Rows,
) -> Result<Result<Slot, Option<Edge>>, Refusal> {
    let kind = anchor(&d.anchor);
    let at = match &d.anchor {
        Anchor::At(at) => Some(at),
        _ => None,
    };
    let held = at.and_then(|at| {
        walk(rows, Some(&at.identity), None)
            .and_then(|i| rows.iter().nth(i))
            .map(|(p, r)| (p.clone(), r.generation))
    });
    let mut checked = false;
    let mut found = None;
    loop {
        match k::col_run_center(
            kind,
            local.is_some(),
            held.is_some(),
            found.is_some(),
            checked,
        )
        .unwrap()
        {
            1 => return Ok(Ok(local.unwrap())),
            2 => return seek(reader, reader.keys.lo.clone(), true, false),
            3 => return seek(reader, reader.keys.hi.clone(), false, false),
            4 => return Ok(Ok(held.unwrap())),
            5 => {
                found = reader.locate(at.unwrap())?;
                checked = true
            }
            6 => {
                let (p, r) = found.unwrap();
                let g = r.generation;
                rows.insert(p.clone(), r);
                return Ok(Ok((p, g)));
            }
            7 => {
                return seek(
                    reader,
                    near(&reader.position(&at.unwrap().position)?, false),
                    true,
                    true,
                )
            }
            _ => unreachable!(),
        }
    }
}
fn side_bounds(at: &[u8], dir: bool) -> (Bound<&[u8]>, Bound<&[u8]>) {
    if dir {
        (Bound::Excluded(at), Bound::Unbounded)
    } else {
        (Bound::Unbounded, Bound::Excluded(at))
    }
}
fn extend(
    reader: &Reader<'_, '_, impl Store>,
    v: &View,
    rows: &Rows,
    at: &[u8],
    dir: bool,
    visible: u32,
    target: u32,
) -> Result<Side, Refusal> {
    let edge = if dir { &v.high } else { &v.low };
    let retained = if open(edge) && v.limited {
        let a = v.anchor.as_ref().ok_or(Refusal::DamagedStore)?;
        v.rows
            .range(side_bounds(&reader.position(&a.position)?, dir))
            .len()
    } else {
        0
    };
    let mut range = rows.range(side_bounds(at, dir));
    let mut plan = [0; 3];
    let action = k::col_run_extend(
        open(edge),
        v.limited,
        visible,
        target,
        u32::try_from(retained).expect("collection ABI range"),
        u32::try_from(range.len()).expect("collection ABI range"),
        &mut plan,
    )
    .unwrap();
    let mut positions = Vec::with_capacity(plan[1] as usize);
    loop {
        let (p, r) =
            match k::col_run_take(plan[1], positions.len().try_into().unwrap(), dir).unwrap() {
                0 => break,
                1 => range.next().unwrap(),
                2 => range.next_back().unwrap(),
                _ => unreachable!(),
            };
        positions.push((p.clone(), r.generation));
    }
    let mut stop = (action == 1).then(|| edge.clone());
    if plan[2] != 0 {
        let next = reader.scan(reader.cut(&edge.cut)?, dir, plan[2] as usize)?;
        positions.extend(next.positions);
        stop = next.stop
    }
    Ok(Side {
        positions,
        stop,
        target: (action == 3).then_some(plan[0] as usize),
    })
}
pub(super) fn end(dir: bool) -> Edge {
    Edge {
        state: EdgeState::End,
        cut: if dir { Cut::High } else { Cut::Low },
    }
}
fn edge(rows: &Rows, side: &Side, at: &Slot, count: usize, dir: bool) -> Edge {
    let code = k::col_run_edge(
        u32::try_from(count).expect("collection ABI range"),
        u32::try_from(side.positions.len()).expect("collection ABI range"),
        side.stop.is_some(),
        dir,
    )
    .unwrap();
    if code == 0 {
        return side.stop.clone().unwrap();
    }
    let outer = count.checked_sub(1).map_or(at, |i| &side.positions[i]);
    let p = rows[&outer.0].value.at.position.clone();
    Edge {
        state: EdgeState::Loaded,
        cut: if code == 2 {
            Cut::After(p)
        } else {
            Cut::Before(p)
        },
    }
}
pub(super) fn read(
    reader: &Reader<'_, '_, impl Store>,
    d: &Demand,
    lease: Option<&Lease>,
    stationary: bool,
    head: u64,
) -> Result<View, Refusal> {
    let f = forward(d);
    let mode = k::col_run_cache(
        lease.is_some(),
        lease.is_some_and(|l| l.h[10] != 0),
        stationary,
    )
    .unwrap();
    let mut held = match mode {
        0 => Rows::new(),
        _ => reader.patch(lease.unwrap())?,
    };
    let cached = (mode == 2).then(|| &lease.unwrap().view);
    let found = cached
        .map(|v| local(reader, d, v, &held))
        .transpose()?
        .flatten();
    let cached = cached.filter(|_| found.is_some());
    let at = match center(reader, d, found, &mut held)? {
        Ok(at) => at,
        Err(gap) => {
            return Ok(View {
                head,
                anchor: None,
                low: gap.clone().unwrap_or_else(|| end(false)),
                high: gap.unwrap_or_else(|| end(true)),
                forward: f,
                limited: false,
                rows: Arc::default(),
                keys: Arc::default(),
            })
        }
    };
    let side = |dir| {
        let target = k::col_run_target(d.before, d.after, f, dir).unwrap();
        match cached {
            Some(v) => extend(
                reader,
                v,
                &held,
                &at.0,
                dir,
                if dir { d.after } else { d.before },
                target,
            ),
            None => reader.scan(near(&at.0, dir), dir, target as usize + 1),
        }
    };
    let sides = [side(false)?, side(true)?];
    let mut plan = [0; 4];
    let target = |i: usize| {
        sides[i].target.map_or(u32::MAX, |v| {
            u32::try_from(v).expect("collection ABI range")
        })
    };
    assert!(k::col_run_counts(
        d.before,
        d.after,
        u32::try_from(sides[0].positions.len()).expect("bounded view"),
        u32::try_from(sides[1].positions.len()).expect("bounded view"),
        target(0),
        target(1),
        f,
        &mut plan
    )
    .unwrap());
    let slots = |counts: [usize; 2]| {
        let at = &at;
        let sides = &sides;
        (0..).map_while(move |i| {
            match k::col_run_slot(
                u32::try_from(counts[0]).expect("collection ABI range"),
                u32::try_from(counts[1]).expect("collection ABI range"),
                i,
            )
            .unwrap()
            {
                u32::MAX => None,
                0 => Some(at.clone()),
                n => Some(sides[((n - 1) % 2) as usize].positions[((n - 1) / 2) as usize].clone()),
            }
        })
    };
    let mut bodies = reader.gather(slots([plan[2] as usize, plan[3] as usize]), held)?;
    let origin = bodies.get(&at.0).ok_or(Refusal::DamagedStore)?;
    let anchor = Some(origin.value.at.clone());
    let sizes = [0, 1].map(|i| {
        sides[i]
            .positions
            .iter()
            .take(plan[2 + i] as usize)
            .map(|(p, _)| bodies[p].bytes)
            .collect::<Vec<_>>()
    });
    let count = trim(
        [plan[0] as usize, plan[1] as usize],
        &sizes,
        origin.bytes,
        f,
    )?;
    let low = edge(&bodies, &sides[0], &at, count[0], false);
    let high = edge(&bodies, &sides[1], &at, count[1], true);
    let mut rows = Rows::new();
    for (pos, _) in slots(count) {
        let r = bodies.remove(&pos).ok_or(Refusal::DamagedStore)?;
        rows.insert(pos, r)
    }
    let keys = rows
        .iter()
        .map(|(p, v)| (v.key.clone(), p.clone()))
        .collect();
    let limited = k::col_run_limited(
        &plan,
        u32::try_from(count[0]).expect("collection ABI range"),
        u32::try_from(count[1]).expect("collection ABI range"),
        cached.is_some(),
        cached.is_some_and(|v| v.limited),
    )
    .unwrap();
    Ok(View {
        head,
        anchor,
        low,
        high,
        forward: f,
        limited,
        rows: Arc::new(rows),
        keys: Arc::new(keys),
    })
}
