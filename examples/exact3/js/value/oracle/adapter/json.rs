use crate::{bridge, k, transfer};
pub(crate) fn received(pairs: Vec<(String, Json)>) -> Json {
    Json::Object(Object(pairs))
}

fn copied(op: u32, input: &[u8]) -> Json {
    let buf = bridge::call(|dst| k::jv_copy_tree(op, input, dst).unwrap()).unwrap();
    transfer::receive(&mut &buf[1..], buf[0])
}
fn loan(j: &Json) -> Vec<u8> {
    let mut b = vec![];
    transfer::loan(&mut b, "", j);
    b
}
impl Clone for Json {
    fn clone(&self) -> Self {
        copied(0, &loan(self))
    }
}
impl PartialEq for Json {
    fn eq(&self, other: &Self) -> bool {
        k::jv_equal_tree(&loan(self), &loan(other)).unwrap()
    }
}
impl PartialEq for Number {
    fn eq(&self, other: &Self) -> bool {
        Json::Number(*self) == Json::Number(*other)
    }
}
impl From<&serde_json::Value> for Json {
    fn from(j: &serde_json::Value) -> Self {
        copied(3, &crate::declared::loan(j).0)
    }
}
impl From<Json> for serde_json::Value {
    fn from(j: Json) -> Self {
        native(copied(1, &loan(&j)))
    }
}
fn native(j: Json) -> serde_json::Value {
    use serde_json::Value as J;
    match j {
        Json::Null => J::Null,
        Json::Bool(b) => J::Bool(b),
        Json::Number(Number::PosInt(n)) => J::Number(n.into()),
        Json::Number(Number::NegInt(n)) => J::Number(n.into()),
        Json::Number(Number::Float(n)) => J::Number(serde_json::Number::from_f64(n).unwrap()),
        Json::String(s) => J::String(s),
        Json::Array(v) => J::Array(v.into_iter().map(native).collect()),
        Json::Object(o) => J::Object(o.0.into_iter().map(|(k, v)| (k, native(v))).collect()),
    }
}

impl Clone for Object {
    fn clone(&self) -> Self {
        let Json::Object(v) = copied(0, &self.encoded()) else {
            unreachable!()
        };
        v
    }
}
impl PartialEq for Object {
    fn eq(&self, other: &Self) -> bool {
        k::jv_equal_tree(&self.encoded(), &other.encoded()).unwrap()
    }
}
impl Object {
    fn encoded(&self) -> Vec<u8> {
        let mut b = vec![0; 4];
        transfer::object_loan(&mut b, self);
        b
    }
    pub const fn new() -> Self {
        Self(Vec::new())
    }
    pub(crate) fn of(v: Vec<(String, Json)>) -> Self {
        let Json::Object(o) = copied(2, &loan(&received(v))) else {
            unreachable!()
        };
        o
    }
    fn command(&self, op: u32, key: &str) -> (u32, usize) {
        let len = u32::try_from(self.0.len()).unwrap();
        let mut step = k::jv_seek(op, 0, len).unwrap();
        while step.action == 5 {
            let name = self.0[step.slot as usize].0.as_bytes();
            step = k::jv_member(op, step.lo, step.hi, name, key.as_bytes()).unwrap();
        }
        (step.action, step.slot as usize)
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self.command(0, key) {
            (1, i) => Some(&self.0[i].1),
            (0, _) => None,
            _ => unreachable!(),
        }
    }
    pub fn insert(&mut self, key: String, value: Json) -> Option<Json> {
        match self.command(1, &key) {
            (2, i) => {
                #[cfg(test)]
                INSERT_SHIFTS.with(|s| s.set(s.get() + self.0.len() - i));
                self.0.insert(i, (key, value));
                None
            }
            (3, i) => Some(std::mem::replace(&mut self.0[i].1, value)),
            _ => unreachable!(),
        }
    }
    pub fn remove(&mut self, key: &str) -> Option<Json> {
        match self.command(2, key) {
            (4, i) => Some(self.0.remove(i).1),
            (0, _) => None,
            _ => unreachable!(),
        }
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn iter(&self) -> impl Iterator<Item = (&String, &Json)> {
        self.0.iter().map(|(k, v)| (k, v))
    }
    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.iter().map(|(k, _)| k)
    }
}

impl Json {
    fn raw(&self) -> (u32, u64) {
        match self {
            Json::Null => (0, 0),
            Json::Bool(b) => (1, *b as u64),
            Json::Number(Number::Float(n)) => (2, n.to_bits()),
            Json::Number(Number::PosInt(n)) => (6, *n),
            Json::Number(Number::NegInt(n)) => (7, *n as u64),
            Json::String(_) => (3, 0),
            Json::Array(_) => (4, 0),
            Json::Object(_) => (5, 0),
        }
    }
    fn read(&self, request: u32) -> Option<u64> {
        let (tag, bits) = self.raw();
        k::jv_accessible(tag, bits, request)
            .unwrap()
            .then(|| k::jv_payload(tag, bits, request).unwrap())
    }
    pub fn is_null(&self) -> bool {
        self.read(0).is_some()
    }
    pub fn as_bool(&self) -> Option<bool> {
        self.read(1).map(|n| n != 0)
    }
    pub fn as_f64(&self) -> Option<f64> {
        self.read(2).map(f64::from_bits)
    }
    pub fn as_u64(&self) -> Option<u64> {
        self.read(6)
    }
    pub fn as_i64(&self) -> Option<i64> {
        self.read(7).map(|n| n as i64)
    }
    pub fn as_str(&self) -> Option<&str> {
        self.read(3)?;
        let Json::String(s) = self else {
            unreachable!()
        };
        Some(s)
    }
    pub fn as_array(&self) -> Option<&Vec<Json>> {
        self.read(4)?;
        let Json::Array(s) = self else { unreachable!() };
        Some(s)
    }
    pub fn as_object(&self) -> Option<&Object> {
        self.read(5)?;
        let Json::Object(s) = self else {
            unreachable!()
        };
        Some(s)
    }
    pub fn get(&self, key: &str) -> Option<&Json> {
        self.as_object()?.get(key)
    }
    pub fn write(&self, out: &mut String) {
        transfer::write(self, out)
    }
    pub fn text(&self) -> String {
        let mut s = String::new();
        self.write(&mut s);
        s
    }
}
impl Index<usize> for Json {
    type Output = Json;
    fn index(&self, i: usize) -> &Json {
        let Some(v) = self.as_array() else {
            return &NULL;
        };
        if k::jv_borrow(v.len() as u64, i as u64).unwrap() {
            &v[i]
        } else {
            &NULL
        }
    }
}
impl IndexMut<&str> for Json {
    fn index_mut(&mut self, key: &str) -> &mut Json {
        let tag = self.raw().0;
        let action = bridge::call(|dst| k::jv_edit(tag, dst).unwrap())
            .unwrap_or_else(|message| panic!("{message}"));
        if action[0] != 0 {
            *self = Json::Object(Object::new());
        }
        let Json::Object(o) = self else {
            unreachable!()
        };
        let (action, i) = o.command(3, key);
        match action {
            1 => (),
            2 => o.0.insert(i, (key.to_owned(), Json::Null)),
            _ => unreachable!(),
        }
        &mut o.0[i].1
    }
}
impl From<i64> for Json {
    fn from(n: i64) -> Self {
        Self::Number(match k::jv_payload(7, n as u64, 8).unwrap() {
            6 => Number::PosInt(n as u64),
            7 => Number::NegInt(n),
            _ => unreachable!(),
        })
    }
}
impl PartialEq<str> for Json {
    fn eq(&self, s: &str) -> bool {
        self.as_str()
            .is_some_and(|a| k::jv_strings(a.as_bytes(), s.as_bytes()).unwrap())
    }
}
impl PartialEq<&str> for Json {
    fn eq(&self, s: &&str) -> bool {
        self == *s
    }
}
impl PartialEq<String> for Json {
    fn eq(&self, s: &String) -> bool {
        self == s.as_str()
    }
}
impl PartialEq<bool> for Json {
    fn eq(&self, other: &bool) -> bool {
        let (tag, bits) = self.raw();
        k::jv_scalar_equal(tag, bits, 1, u64::from(*other)).unwrap()
    }
}
impl PartialEq<i32> for Json {
    fn eq(&self, other: &i32) -> bool {
        let (tag, bits) = self.raw();
        k::jv_scalar_equal(tag, bits, 7, i64::from(*other) as u64).unwrap()
    }
}
impl PartialEq<u64> for Json {
    fn eq(&self, other: &u64) -> bool {
        let (tag, bits) = self.raw();
        k::jv_scalar_equal(tag, bits, 6, *other).unwrap()
    }
}
