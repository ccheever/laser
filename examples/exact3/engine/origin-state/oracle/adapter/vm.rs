use super::*;
use std::collections::HashMap;
#[allow(unused_imports)]
mod k {
    include!(concat!(env!("S"), "/state/state.rs"));
}

pub(super) struct Vm {
    session: RefCell<k::host::Session>,
    mirrors: RefCell<HashMap<u32, Value>>,
    records: RefCell<HashMap<usize, u32>>,
}
impl Vm {
    pub fn new() -> Self {
        let mut s = k::host::Session::new(1).unwrap();
        s.create(0).unwrap();
        let vm = Self {
            session: RefCell::new(s),
            mirrors: Default::default(),
            records: Default::default(),
        };
        vm.call(0, &[]);
        vm
    }
    // No K handles may be held across collection except pinned site offsets.
    pub fn collect(&self) {
        if self.call(57, &[]) == 0 {
            return;
        }
        let old = std::mem::take(&mut *self.mirrors.borrow_mut());
        let keys = old.keys().copied().collect::<Vec<_>>();
        let mut ids = keys.clone();
        let live = self.session.borrow_mut().reclaim(0, &mut ids).unwrap();
        assert_ne!(live, 0);
        self.records.borrow_mut().clear();
        for (p, id) in keys.into_iter().zip(ids) {
            if id != 0 {
                self.mirror(id, &old[&p]);
            }
        }
    }
    pub fn call(&self, op: u32, args: &[u32]) -> u32 {
        self.wide(op, args, 0)
    }
    pub fn wide(&self, op: u32, args: &[u32], x: u64) -> u32 {
        let mut a = [0; 5];
        a[..args.len()].copy_from_slice(args);
        self.session
            .borrow_mut()
            .call(0, op, a[0], a[1], a[2], a[3], a[4], x)
            .unwrap()
    }
    pub fn get(&self, p: u32) -> u32 {
        self.session.borrow_mut().get(0, p).unwrap()
    }
    pub fn set(&self, p: u32, x: u32) {
        assert!(self.session.borrow_mut().put(0, p, x).unwrap());
    }
    pub fn load(&self, p: u32) -> u64 {
        self.get(p) as u64 | (self.get(p + 1) as u64) << 32
    }
    pub fn size(&self, n: usize) -> u32 {
        assert_eq!(
            self.wide(53, &[], n as u64),
            0,
            "length exceeds the K word range"
        );
        n.try_into().unwrap()
    }
    pub fn index(&self, n: usize) -> u32 {
        assert_eq!(
            self.wide(53, &[1], n as u64),
            0,
            "index exceeds the K handle range"
        );
        n.try_into().unwrap()
    }
    pub fn stamp_status(status: u32) {
        match status {
            101 => unreachable!("the ordered window holds rows"),
            102 => panic!("index out of bounds"),
            103 => unreachable!("the selected order field is numeric"),
            104 => unreachable!("the selected writes add or put rows"),
            _ => {}
        }
    }
    pub fn block(&self, words: &[u32]) -> u32 {
        let p = self.call(1, &[self.size(words.len())]);
        for (i, &x) in words.iter().enumerate() {
            self.set(p + u32::try_from(i).unwrap(), x)
        }
        p
    }
    pub fn vec(&self, tag: u32, items: impl IntoIterator<Item = u32>) -> u32 {
        let items = items.into_iter();
        self.size(items.size_hint().0);
        let v = self.call(3, &[tag]);
        for x in items {
            self.call(4, &[v, x]);
        }
        v
    }
    pub fn items(&self, v: u32) -> impl Iterator<Item = u32> + '_ {
        let start = self.get(v + 1);
        (0..self.get(v)).map(move |i| self.get(start + i))
    }
    pub fn text(&self, s: &str) -> u32 {
        self.session.borrow_mut().text(0, s.as_bytes()).unwrap()
    }
    pub fn string(&self, v: u32) -> String {
        String::from_utf8(self.items(v).map(|x| x as u8).collect()).unwrap()
    }
    pub fn number(&self, n: f64) -> u32 {
        self.wide(5, &[], n.to_bits())
    }
    pub fn put_value(&self, val: &Value) -> u32 {
        let p = match val {
            Value::Number(x) => self.number(*x),
            Value::Bool(x) => self.call(2, &[*x as u32, 0, 0, 2]),
            Value::Record(r) => {
                let key = r.as_ptr() as usize;
                if let Some(&v) = self.records.borrow().get(&key) {
                    return v;
                }
                self.vec(4, r.iter().map(|x| self.put_value(x)))
            }
            Value::List(r) => self.vec(5, r.iter().map(|x| self.put_value(x))),
            Value::Option(None) => self.call(3, &[6]),
            Value::Option(Some(x)) => self.vec(7, [self.put_value(x)]),
            Value::Unit => self.call(3, &[8]),
            _ => self.text(val.as_str().unwrap()),
        };
        self.mirror(p, val);
        p
    }
    fn mirror(&self, p: u32, val: &Value) {
        if let Value::Record(r) = val {
            self.records.borrow_mut().insert(r.as_ptr() as usize, p);
            self.mirrors.borrow_mut().insert(p, val.clone());
        }
    }
    pub fn value(&self, p: u32) -> Value {
        if let Some(x) = self.mirrors.borrow().get(&p) {
            return x.clone();
        }
        let v = match self.get(p + 3) {
            1 => Value::Number(f64::from_bits(self.load(p))),
            2 => Value::Bool(self.get(p) != 0),
            3 => Value::str(&self.string(p)),
            4 => Value::record(self.rows(p)),
            5 => Value::list(self.rows(p)),
            6 => Value::Option(None),
            7 => Value::some(self.value(self.get(self.get(p + 1)))),
            8 => Value::Unit,
            tag => panic!("bad VM value {tag} at {p}"),
        };
        self.mirror(p, &v);
        v
    }
    pub fn rows(&self, v: u32) -> Vec<Value> {
        self.items(v).map(|p| self.value(p)).collect()
    }
    pub fn writes(&self, v: u32) -> Vec<(SlotsId, Value)> {
        self.items(v)
            .map(|w| (SlotsId(self.get(w)), self.value(self.get(w + 1))))
            .collect()
    }
    pub fn put_op(&self, o: Op) -> u32 {
        let p = self.call(1, &[4]);
        self.wide(6, &[p], o.epoch);
        self.wide(6, &[p + 2], o.counter);
        p
    }
    pub fn op(&self, p: u32) -> Op {
        Op {
            epoch: self.load(p),
            counter: self.load(p + 2),
        }
    }
    pub fn put_head(&self, h: Head) -> u32 {
        self.wide(7, &[h.last_op.map_or(0, |o| self.put_op(o))], h.seq)
    }
    pub fn head(&self, p: u32) -> Head {
        let op = self.get(p + 2);
        Head {
            seq: self.load(p),
            last_op: (op != 0).then(|| self.op(op)),
        }
    }
    pub fn put_draw(&self, d: RecordedDraw) -> u32 {
        let data = self.vec(0, d.bytes.into_iter().map(u32::from));
        let p = self.wide(7, &[d.site], d.turn);
        self.set(p + 3, data);
        p
    }
    pub fn draw(&self, p: u32) -> RecordedDraw {
        RecordedDraw {
            turn: self.load(p),
            site: self.get(p + 2),
            bytes: self.items(self.get(p + 3)).map(|x| x as u8).collect(),
        }
    }
    pub fn answer(&self, a: &OriginAnswer) -> u32 {
        let err = |why: &PortRefusal| {
            self.put_value(&Value::some(Value::record(vec![
                Value::str(why.code),
                Value::str(&why.message),
                Value::str(&why.reason),
            ])))
        };
        let rows = |r: &[Value]| self.vec(0, r.iter().map(|x| self.put_value(x)));
        let read_id = |read: u64| self.wide(7, &[], read);
        use OriginAnswer::*;
        self.block(&match a {
            Opened(Ok(h)) => [1, 0, self.put_head(*h), 0, 0],
            Opened(Err(w)) => [2, 0, 0, err(w), 0],
            Committed { op, head } => [3, self.put_op(*op), self.put_head(*head), 0, 0],
            Refused { op, why } => [4, self.put_op(*op), 0, err(why), 0],
            Reconcile { op } => [5, self.put_op(*op), 0, 0, 0],
            Window {
                read,
                rows: Ok((h, r)),
            } => [6, read_id(*read), self.put_head(*h), rows(r), 0],
            Window { read, rows: Err(w) } => [7, read_id(*read), 0, err(w), 0],
            Sourced => [8, 0, 0, 0, 0],
            Served(Ok(h)) => [9, 0, self.put_head(*h), 0, 0],
            Served(Err(w)) => [10, 0, 0, err(w), 0],
            Paged {
                head,
                more,
                rows: r,
            } => [11, 0, self.put_head(*head), rows(r), *more as u32],
        })
    }
    pub fn point(&self, p: u32) -> Point {
        let key = || self.string(self.get(p + 1));
        let data = self.get(p + 2);
        let field = |v| match self.value(v) {
            Value::Number(n) => Field::Number(n),
            Value::Bool(b) => Field::Bool(b),
            s => Field::Text(s.as_str().unwrap().into()),
        };
        match self.get(p) {
            1 => Point::Add(self.items(data).map(field).collect()),
            2 => Point::Put(self.items(data).map(field).collect()),
            3 => Point::Set {
                key: key(),
                fields: self
                    .items(data)
                    .collect::<Vec<_>>()
                    .chunks_exact(2)
                    .map(|a| (a[0], field(a[1])))
                    .collect(),
            },
            4 => Point::Remove(key()),
            _ => unreachable!(),
        }
    }
}
