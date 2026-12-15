pub mod wire;
pub use schema_k::*;

pub fn call(f: impl Fn(&[u8], &mut [u8]) -> Result<i64, LaserError>, src: &[u8]) -> Result<String, String> {
    u32::try_from(src.len()).expect("schema input exceeds ABI");
    let mut dst = vec![0; src.len().max(128)];
    loop {
        let n = f(src, &mut dst).expect("K schema trap");
        match n {
            -1 => {
                let previous = u32::try_from(dst.len()).unwrap();
                let next = previous.saturating_mul(2);
                assert!(next > previous, "schema output exceeds ABI");
                dst.resize(usize::try_from(next).unwrap(), 0);
            }
            -2 => panic!("invalid schema input"),
            _ => {
                let written = usize::try_from(if n < 0 { -3 - n } else { n }).unwrap();
                assert!(written <= dst.len(), "invalid K result length");
                dst.truncate(written);
                let text = String::from_utf8(dst).unwrap();
                return if n < 0 { Err(text) } else { Ok(text) };
            }
        }
    }
}

pub mod rows;
pub use rows::Loan;
pub fn index(answer: Result<String, String>) -> Option<usize> {
    answer.ok().map(|v| v.parse().unwrap())
}

pub fn fields(mut text:&str) -> Vec<String> {
    let mut rows=Vec::new();
    while !text.is_empty() {
        let n=usize::from_str_radix(&text[..8],16).unwrap();
        rows.push(text[8..8+n].to_string());
        text=&text[8+n..];
    }
    rows
}

// Only for a complete result published by K. K already bounded the
// Contract grammar. Its JSON framing adds levels around a valid type.
pub fn published<T: serde::de::DeserializeOwned>(text: &str) -> Result<T,serde_json::Error> {
    let mut de=serde_json::Deserializer::from_str(text);
    de.disable_recursion_limit();
    let value=T::deserialize(&mut de)?;
    de.end()?;
    Ok(value)
}

// Float slots alone may contain these wire tokens. A bare null always
// means an absent bound. No substitution is made in user strings.
pub fn float_bound<'de,D:serde::Deserializer<'de>>(d:D)->Result<Option<f64>,D::Error>{
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Bound { Finite(f64), Special(String) }
    use serde::Deserialize;
    Ok(match Option::<Bound>::deserialize(d)? {
        None=>None,
        Some(Bound::Finite(x))=>Some(x),
        Some(Bound::Special(s))=>Some(match s.as_str(){
            "inf"=>f64::INFINITY,"-inf"=>f64::NEG_INFINITY,"NaN"=>f64::NAN,
            _=>return Err(serde::de::Error::custom("invalid K float slot"))
        })
    })
}
