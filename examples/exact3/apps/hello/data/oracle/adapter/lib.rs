include!(env!("BINDINGS"));
use exact_data_seam::{DataError, DataSource, Value};
#[derive(Default, Clone, Copy)]
pub struct Hello;
impl DataSource for Hello {
    fn query(&mut self, source: &str, _: &[Value]) -> Result<Value, DataError> {
        let mut dst = vec![0; source.len()];
        if std::env::var_os("SKIP_K").is_some() {
            return Ok(Value::Unit);
        }
        assert_eq!(ffi::hd_query(source.as_bytes(), &mut dst).unwrap(), 1);
        Err(DataError::UnknownSource(String::from_utf8(dst).unwrap()))
    }
}
