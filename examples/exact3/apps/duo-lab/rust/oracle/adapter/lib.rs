mod k {
    include!(env!("K_ABI"));
}
use exact_data_seam::{DataError, DataSource, Value};
const MULTIPLIER: u32 = 1664525;
#[cfg(test)]
mod tests;
#[cfg(test)]
use tests::DuoData;
#[cfg(not(test))]
struct DuoData;
fn query(s: &str, argc: usize, size: usize, factor: u32) -> (Result<Value, DataError>, usize) {
    let mut buf = vec![0; k::duo_loan(s.as_bytes()).unwrap() as usize];
    #[cfg(not(test))]
    let status = k::duo_answer(s.as_bytes(), argc.try_into().unwrap(), &mut buf).unwrap();
    #[cfg(test)]
    let status = k::duo_query(
        s.as_bytes(),
        argc.try_into().unwrap(),
        size.try_into().unwrap(),
        factor,
        &mut buf,
    )
    .unwrap();
    let v = match status {
        -2 => Err(DataError::UnknownSource(s.into())),
        -3 => {
            let len = k::duo_bad_arguments(&mut buf).unwrap();
            buf.truncate(len as usize);
            Err(DataError::BadArguments(String::from_utf8(buf).unwrap()))
        }
        n if n >= 0 => {
            return (
                Ok(Value::from_bytes(&buf[..n as u32 as usize]).unwrap()),
                (n >> 32) as usize,
            )
        }
        _ => Err(DataError::Unavailable(format!("K refusal {status}"))),
    };
    (v, 0)
}
impl DataSource for DuoData {
    fn query(&mut self, s: &str, args: &[Value]) -> Result<Value, DataError> {
        #[cfg(test)]
        let size = self.size(u32::MAX as usize);
        #[cfg(not(test))]
        let size = u32::MAX as usize;
        #[cfg(test)]
        if s == "feed" && args.is_empty() {
            self.seed_feed(size);
        }
        let (v, _draws) = query(s, args.len(), size, MULTIPLIER);
        #[cfg(test)]
        self.rng(0).charge(_draws);
        v
    }
}
exact_logic_abi::export!(DuoData, DuoData, stateless);

// Only the two private mutation controls need the original helper signatures.
// Their closures already receive the entire K answer including field order.
#[cfg(test)]
const TITLES: [(); 24] = [(); 24];
#[cfg(test)]
struct Lcg<const F: u32> {
    state: u32,
    draws: std::rc::Rc<std::cell::Cell<usize>>,
}
#[cfg(test)]
impl<const F: u32> Lcg<F> {
    fn charge(&self, n: usize) {
        self.draws.set(self.draws.get() + n);
    }
    fn rows(&self, name: &str, n: usize) -> Value {
        let (v, draws) = query(name, 0, n, F);
        self.charge(draws);
        v.unwrap()
    }
}
#[cfg(test)]
fn items<const F: u32>(rng: &mut Lcg<F>, titles: &[()]) -> Value {
    assert_eq!(rng.state, 1076);
    rng.rows("items", titles.len())
}
#[cfg(test)]
fn feed(rng: &mut Lcg<MULTIPLIER>, n: usize) -> Value {
    assert_eq!(rng.state, 669);
    rng.rows("feed", n)
}
#[cfg(test)]
fn keyboard_rows(n: usize) -> Value {
    query("keyboardRows", 0, n, MULTIPLIER).0.unwrap()
}
#[cfg(test)]
fn answer(
    args: &[Value],
    orders: &[&[&str]],
    get: impl FnOnce() -> Value,
) -> Result<Value, DataError> {
    assert!(args.is_empty());
    let v = get();
    let Value::Record(ref fields) = v else {
        panic!()
    };
    assert_eq!(
        fields[0],
        Value::list(
            orders
                .iter()
                .map(|row| Value::list(row.iter().copied().map(Value::str).collect()))
                .collect()
        )
    );
    Ok(v)
}
