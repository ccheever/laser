// Validate the largest slice (16 u32s per TOML event) before allocation.
fn event_capacity(n: usize) -> Result<usize, &'static str> {
    let words = n.checked_mul(16).ok_or("TOML event capacity overflow")?;
    u32::try_from(words).map_err(|_| "TOML events exceed ABI capacity")?;
    Ok(words)
}

fn wire_capacity(lengths: [usize; 5]) -> Result<usize, &'static str> {
    // Scratch is sized by actual K demand. Long comments need almost
    // no events. Each incoming slice has its own ABI length.
    let mut total = 128usize;
    for n in lengths {
        u32::try_from(n).map_err(|_| "input exceeds ABI capacity")?;
        total = total.saturating_add(n).min(65536);
    }
    Ok(total)
}

// Allocate the last representable slice before reporting exhaustion.
fn larger_capacity(n: usize) -> Result<usize, &'static str> {
    if n >= u32::MAX as usize {
        return Err("output capacity overflow");
    }
    Ok(n.saturating_mul(2).min(u32::MAX as usize))
}
