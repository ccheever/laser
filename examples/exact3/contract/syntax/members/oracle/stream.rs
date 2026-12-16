// A logical field crosses 2^32 without requiring two resident 4 GiB buffers.
// Each page has an independently identifiable offset. Compare all bytes.
use contract_syntax::params::ParamValue;
use members_ffi as k;

fn main() {
    let total = (1u64 << 32) + 37;
    let mut offset = 0u64;
    let mut dst = [0; 65536];
    let mut pages = 0;
    while offset < total {
        let room = k::cs_mem_window(total, offset, 1).unwrap();
        assert_eq!(
            u64::from(room),
            (total - offset).min(u64::from(u32::MAX - 1))
        );
        let size = dst.len().min(room as usize);
        let mut page = format!("{offset:016x}");
        page.extend(std::iter::repeat_n('x', size - page.len()));
        let n = k::cs_param_text(false, 0, page.as_bytes(), &mut dst[..size]).unwrap();
        let expected = ParamValue::Str(page).text();
        assert_eq!(n as usize, size);
        assert!(
            dst[..size] == *expected.as_bytes(),
            "different bytes at {offset}"
        );
        offset += u64::from(n);
        pages += 1;
    }
    assert_eq!(offset, total);
    println!("{offset} streamed bytes across {pages} K loans");
}
