// Back the boundary cases with zero pages. Only the first ELF header is read.
#[cfg(all(unix, target_pointer_width = "64"))]
pub fn compare() {
    use crate::{bridge, payload, xtc};
    let limit = u32::MAX as usize;
    let extent = limit + 1;
    // SAFETY: A private anonymous mapping is zero initialized and read only.
    // No slice escapes this scope or outlives the unmap.
    let address = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            extent,
            libc::PROT_READ,
            libc::MAP_PRIVATE | libc::MAP_ANON,
            -1,
            0,
        )
    };
    assert_ne!(address, libc::MAP_FAILED);
    {
        // SAFETY: The successful mapping above covers extent bytes, below isize::MAX.
        let data = unsafe { std::slice::from_raw_parts(address.cast::<u8>(), extent) };
        for size in [(1 << 31) - 1, 1 << 31, limit - 13, limit - 12, limit] {
            let file = &data[..size];
            let rust = payload::verify_android_so(file, "a.so").unwrap_err();
            let k = bridge::verify_android_so(file, "a.so").unwrap_err();
            assert_eq!(
                (rust.code, rust.reason, rust.remedy),
                (k.code, k.reason, k.remedy)
            );
            let mut job = [0; 32];
            job[0] = 8;
            job[1] = 13;
            job[4] = 4;
            job[7] = 12;
            job[18] = 8;
            job[22] = 32;
            let mut pool = *b"\0\0\0\0\x04\0\0\0a.so";
            let mut reply = [0; 8];
            reply[0] = 13;
            reply[7] = size as u64;
            let step = xtc::xtc_payload_step(1, b"\x08\x01", &mut job, &mut pool, &reply, file);
            assert_eq!(step.unwrap(), 0);
            assert_eq!((job[10], job[15], job[25]), (1, 80, 5));
            assert_eq!(job[7], 12);
            assert_eq!(&pool[8..], b"a.so");
        }
    }
    // SAFETY: The slices above are dead and the original mapping is still live.
    assert_eq!(unsafe { libc::munmap(address, extent) }, 0);
    println!("{{\"comparisons\":5,\"largest\":{limit}}}");
}

#[cfg(not(all(unix, target_pointer_width = "64")))]
pub fn compare() {
    println!("{{\"unavailable\":\"requires 64-bit Unix mappings\"}}");
}
