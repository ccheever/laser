include!(env!("BINDINGS"));
use exact_data_seam::{DataError, DataSource, Value};
#[derive(Default, Clone, Copy)]
pub struct Hello;
impl DataSource for Hello {
    fn query(&mut self, source: &str, _: &[Value]) -> Result<Value, DataError> {
        let mut dst = vec![0; source.len()];
        // Native str can exceed a single K slice. Each loan ends between
        // scalars. Even an empty name must go through the K owner.
        let mut start: usize = 0;
        loop {
            let end = source.floor_char_boundary(start.saturating_add(1 << 20).min(source.len()));
            let input = &source.as_bytes()[start..end];
            assert_eq!(ffi::hd_query(input, &mut dst[start..end]).unwrap(), 1);
            if end == source.len() {
                break;
            }
            start = end;
        }
        Err(DataError::UnknownSource(String::from_utf8(dst).unwrap()))
    }
}
