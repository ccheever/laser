pub fn probe_columns(
    core: bool,
    rows: BTreeMap<u32, Vec<Track>>,
    key: u32,
    rem: f32,
) -> Result<Option<(Vec<GridTrackSize>, Option<GridAutoRepeat>)>, String> {
    let driver = if core {
        super::driver_grid_without_inline()
    } else {
        super::driver_terminal()
    };
    let installed = install(driver, rows)?;
    let driver = (installed as Box<dyn core::any::Any>)
        .downcast::<super::CoreLayoutDriver>()
        .ok().unwrap();
    Ok(driver.columns.as_ref().unwrap()(key, rem))
}
