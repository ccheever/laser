// Only the device-independent portions of both.rs run in this binary.
use std::path::PathBuf;

mod names {
    include!(env!("DIRECTORY_ABI"));
}
mod pixels {
    include!(env!("TINY_ABI"));
}

fn own(invocation: &str) -> PathBuf {
    let mut buf = vec![0; 38 + invocation.len()];
    let n = names::ffi::gnp_directory(std::process::id(), invocation.as_bytes(), &mut buf).unwrap();
    assert_ne!(n, 0);
    buf.truncate(n as usize);
    if std::env::var_os("BAD_DIRECTORY").is_some() {
        buf.clear();
    }
    let path = std::env::temp_dir().join(String::from_utf8(buf).unwrap());
    assert_eq!(path, original_own(invocation));
    path
}

mod pictures {
    include!(env!("PICTURE_FIELDS"));

    fn differs(a: &[u8], b: &[u8], [w,h]: [u32;2]) -> Result<Option<Differs>,String> {
        let d = super::pixels::ffi::gnp_diff(a, b, w, h).unwrap();
        assert!(d.valid);
        if d.count==0 || std::env::var_os("BAD_PIXELS").is_some() {
            return Ok(None);
        }
        Ok(Some(Differs {
            pixels: d.count as usize,
            largest: d.largest as u8,
            within: [d.left,d.top,d.right,d.bottom],
            first: ([d.first%w,d.first/w],d.ours.to_le_bytes(),d.theirs.to_le_bytes()),
        }))
    }
    include!(env!("PICTURE_MESSAGE"));
}

// These deterministic readbacks test the comparison and seeded error
// assertions. They cannot establish agreement between graphics drivers.
struct Report { pixels: [u32;2] }
struct Frame { report: Report, hash: u64, picture: Option<Vec<u8>> }
fn readback(tag: u8, ticks: u64) -> Frame {
    let rgba = (0..64u8).map(|n| n ^ tag ^ ticks as u8).collect();
    Frame { report: Report { pixels: [8,2] }, hash: ticks, picture: Some(rgba) }
}
