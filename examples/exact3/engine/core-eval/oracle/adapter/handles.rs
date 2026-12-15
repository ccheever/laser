// ABI bookkeeping only. Keys are K heap offsets. K supplies the origin
// for each decoded span, including children of newly allocated values.
#[derive(Default)]
struct Handles(std::cell::RefCell<std::collections::BTreeMap<u32, (usize, Value)>>);
impl Handles {
    fn lend(&self, at: u32, v: &Value) -> u32 {
        let end = match v {
            Value::List(xs) | Value::Record(xs) => xs.iter().fold(at + 5, |p, x| self.lend(p, x)),
            Value::Option(Some(x)) => self.lend(at + 1, x),
            Value::Number(_) => return at + 9,
            Value::Bool(_) => return at + 2,
            Value::Option(None) | Value::Unit => return at + 1,
            _ => at + 5 + v.as_str().unwrap().len() as u32,
        };
        self.0
            .borrow_mut()
            .insert(at, ((end - at) as usize, v.clone()));
        end
    }
    fn read(&self, at: u32, h: &[u8], mem: &[u32], state: &[u64]) -> Value {
        let ctx = Origins {
            handles: self,
            size: h.len(),
            mem,
            state,
        };
        mapped(&mut &h[at as usize..], None, Some(&ctx))
    }
}
struct Origins<'a> {
    handles: &'a Handles,
    size: usize,
    mem: &'a [u32],
    state: &'a [u64],
}
fn mapped(s: &mut &[u8], original: Option<&Value>, ctx: Option<&Origins<'_>>) -> Value {
    if let Some(c) = ctx {
        if matches!(s[0], 2 | 5 | 13 | 14) {
            let n = s.len();
            let origin = k::ce_origin(c.state, c.mem, (c.size - n) as u32).unwrap();
            if let Some((len, v)) = c.handles.0.borrow().get(&origin) {
                *s = &s[*len..];
                return v.clone();
            }
            let result = decode(s, original, ctx);
            c.handles
                .0
                .borrow_mut()
                .insert(origin, (n - s.len(), result.clone()));
            return result;
        }
    }
    decode(s, original, ctx)
}
