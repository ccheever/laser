// Standalone Cargo example. The contract library forbids unsafe code.
use contract::CompileError;
use std::{collections::BTreeMap, path::Path};

fn main() {
    wide_mapping(Path::new("wide.json"));
    println!("checked {} bytes", ABI_LIMIT + 1);
}

// A zero-filled mapping starts with invalid JSON. Both readers can answer
// immediately, so only the first page is touched. No 4 GiB file or heap
// allocation is needed to exercise the generated binding's real boundary.
#[cfg(all(unix, target_pointer_width = "64"))]
fn wide_mapping(path: &Path) {
    let size = ABI_LIMIT + 1;
    // SAFETY: an anonymous private read-only mapping is zero initialized.
    // Its length fits isize, and no reference escapes the mapping lifetime.
    let address = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            size,
            libc::PROT_READ,
            libc::MAP_ANON | libc::MAP_PRIVATE,
            -1,
            0,
        )
    };
    assert_ne!(address, libc::MAP_FAILED);
    let input = unsafe { std::slice::from_raw_parts(address.cast::<u8>(), size) };
    assert_eq!(
        cli_k::cli_surface_read(false, 1, input, &mut [], &mut [], &mut [], &mut []),
        Err(cli_k::LaserError::OverflowTrap)
    );
    let want = serde_json::from_slice::<serde_json::Value>(input)
        .unwrap_err()
        .to_string();
    let error = decode(path, false, 1, input, ABI_LIMIT, cli_k::cli_surface_read).unwrap_err();
    assert_eq!(error.message, want);
    let keys = decode(path, true, 1, input, ABI_LIMIT, cli_k::cli_surface_read).unwrap();
    assert_eq!(keys, Some(Default::default()));
    // SAFETY: all borrows have ended. Release exactly the range returned above.
    assert_eq!(unsafe { libc::munmap(address, size) }, 0);
}
