unsafe extern "C" {
    fn laser_lookup(key: u32, result: *mut u64) -> u32;
}

pub fn lookup(index: usize) -> Result<Option<u32>, &'static str> {
    let key = u32::try_from(index).map_err(|_| "large key")?;
    let mut value = 0;
    // The generated app.h takes one u32 and a disjoint, writable u64.
    let status = unsafe { laser_lookup(key, &mut value) };
    if status != 0 {
        return Err("K trap");
    }
    if value == 0 {
        return Ok(None);
    }
    u32::try_from(value - 1).map(Some).map_err(|_| "refused")
}
