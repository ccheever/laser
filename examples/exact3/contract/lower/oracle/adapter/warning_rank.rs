use crate::LowerError;
/// Stable warning rank.
pub fn rank(id: &str, message: &str) -> u8 {
    cl_ffi::cl_warning_rank_rank(id.as_bytes(), message.as_bytes()).unwrap() as u8
}
/// Only blank on the web.
pub fn web_only(id: &str, message: &str) -> bool {
    cl_ffi::cl_warning_rank_web_only(id.as_bytes(), message.as_bytes()).unwrap()
}
/// Informational warning.
pub fn information(id: &str) -> bool {
    cl_ffi::cl_warning_rank_information(id.as_bytes()).unwrap()
}
/// Site line of the colour warning.
pub fn one_scheme_site(id: &str, message: &str) -> bool {
    cl_ffi::cl_warning_rank_one_scheme_site(id.as_bytes(), message.as_bytes()).unwrap()
}
/// Closing line of the colour warning.
pub fn one_scheme_close(id: &str, message: &str) -> bool {
    cl_ffi::cl_warning_rank_one_scheme_close(id.as_bytes(), message.as_bytes()).unwrap()
}
pub(crate) fn keep_first(out: &mut Vec<LowerError>) {
    let (data, rows) = crate::error::pack(out);
    let mut order = vec![0; out.len()];
    let n = cl_ffi::cl_keep_first(&data, &rows, &mut order).unwrap();
    *out = order[..n as usize]
        .iter()
        .map(|&i| out[i as usize].clone())
        .collect();
}
/// A single summary including the first locations.
pub fn one_scheme_line(close: &str, sites: &[String]) -> String {
    let mut data = Vec::new();
    let mut ends = Vec::new();
    for s in sites {
        data.extend_from_slice(s.as_bytes());
        ends.push(u32::try_from(data.len()).unwrap());
    }
    let mut tmp = vec![0; data.len() + close.len() + 32];
    let mut dst = vec![0; 2 * tmp.len() + data.len() + 128];
    let n =
        cl_ffi::cl_warning_rank_one_scheme_line(close.as_bytes(), &data, &ends, &mut tmp, &mut dst)
            .unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
