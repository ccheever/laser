// The generated types preserve public Rust fields for consumers. Remote
// derives marshal the fields. Only a K-accepted document may cross the API.
include!(concat!(env!("K_ABI"), "/studio.rs"));
use serde_json::value::RawValue;
fn document(id: u32, bytes: &[u8]) -> Result<String, String> {
    let cap = u32::try_from(bytes.len()).map_err(|_| "input exceeds K slice limit")?;
    let mut dst = vec![0; cap.saturating_add(64) as usize];
    loop {
        let size = match id {
            34 => ffi::st_call(0, bytes, &mut dst),
            35 => ffi::st_call(1, bytes, &mut dst),
            17 => ffi::st_call(2, bytes, &mut dst),
            _ => ffi::st_codec(id, bytes, &mut dst),
        }
        .map_err(|e| format!("{e:?}"))?;
        match size {
            -1 if dst.len() < u32::MAX as usize => {
                dst.resize((dst.len() * 2).min(u32::MAX as usize), 0)
            }
            n if n < 0 => return Err(format!("invalid Studio value for type {id}")),
            n => {
                dst.truncate(n as usize);
                return String::from_utf8(dst).map_err(|e| e.to_string());
            }
        }
    }
}
macro_rules! bridge {
    ($ty:ident, $id:literal) => {
        impl Serialize for $ty {
            fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
                use serde::ser::Error;
                let mut bytes = Vec::new();
                $ty::serialize(self, &mut serde_json::Serializer::new(&mut bytes))
                    .map_err(S::Error::custom)?;
                let text = document($id, &bytes).map_err(S::Error::custom)?;
                let raw = RawValue::from_string(text).map_err(S::Error::custom)?;
                raw.serialize(out)
            }
        }
        impl<'de> Deserialize<'de> for $ty {
            fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
                use serde::de::Error;
                let raw = Box::<RawValue>::deserialize(input)?;
                let text = document($id, raw.get().as_bytes()).map_err(D::Error::custom)?;
                $ty::deserialize(&mut serde_json::Deserializer::from_str(&text))
                    .map_err(D::Error::custom)
            }
        }
    };
}
impl Refused {
    pub fn new(code: Code, message: impl Into<String>, fix: impl Into<String>) -> Self {
        let (m, f) = (message.into(), fix.into());
        let total = u32::try_from(m.len() + f.len()).expect("refusal exceeds K slice limit");
        let mut dst = vec![0; total.saturating_add(128) as usize];
        let code = code as u32;
        let n = loop {
            let n = ffi::st_new(code, m.as_bytes(), f.as_bytes(), &mut dst).unwrap();
            if n != -1 {
                break n;
            }
            assert!(
                dst.len() < u32::MAX as usize,
                "encoded refusal exceeds K slice limit"
            );
            dst.resize((dst.len() * 2).min(u32::MAX as usize), 0);
        };
        serde_json::from_slice(&dst[..usize::try_from(n).unwrap()]).unwrap()
    }
}
