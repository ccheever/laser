include!(env!("BINDINGS"));
use exact_data_seam::{DataError, DataSource, Value};
pub struct Letters;
impl DataSource for Letters {
    fn query(&mut self, source: &str, args: &[Value]) -> Result<Value, DataError> {
        let text = args.first().and_then(Value::as_str);
        let mut dst = vec![0; source.len().max(19)];
        let r = ffi::wf_query(
            source.as_bytes(),
            args.len().try_into().unwrap(),
            text.is_some(),
            text.unwrap_or("").as_bytes(),
            &mut dst,
        )
        .unwrap();
        let n = r as u32;
        if r >> 32 == 0 {
            return Ok(Value::Number(n.into()));
        }
        dst.truncate(n as usize);
        let msg = String::from_utf8(dst).unwrap();
        Err(match r >> 32 {
            1 => DataError::UnknownSource(msg),
            2 => DataError::BadArguments(msg),
            _ => panic!("invalid status"),
        })
    }
}
