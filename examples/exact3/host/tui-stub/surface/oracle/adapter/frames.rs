use crate::tui_abi::ffi;
fn frame_fields(
    vm: &mut Vm,
    op: u16,
    width: f64,
    height: f64,
    n: usize,
    opts: [Option<String>; 3],
) -> Result<[u64; 5], JsValue> {
    let mask = u32::from(opts[0].is_some())
        | u32::from(opts[1].is_some()) << 1
        | u32::from(opts[2].is_some()) << 2;
    let [fmt, mode, fit] = opts
        .each_ref()
        .map(|s| s.as_deref().unwrap_or("").as_bytes());
    let mut dst = vec![0; 192 + fmt.len() + mode.len() + fit.len()];
    let mut frame = [0; 5];
    let len = ffi::tui_frame(
        u32::from(op),
        width,
        height,
        n as u64,
        mask,
        fmt,
        mode,
        fit,
        &mut frame,
        &mut dst,
    )
    .unwrap();
    if len != 0 {
        return Err(make_err(
            vm,
            std::str::from_utf8(&dst[..len as usize]).unwrap(),
        ));
    }
    Ok(frame)
}

fn pixel_fields(
    vm: &mut Vm,
    width: f64,
    height: f64,
    mut data: registry::host::Session,
    opts: [Option<String>; 3],
) -> Result<PixelFrame, JsValue> {
    let [w, h, fmt, mode, fit] = frame_fields(
        vm,
        OP_PRESENT_PIXELS,
        width,
        height,
        data.extent(0).unwrap() as usize,
        opts,
    )?;
    Ok(PixelFrame {
        width: w as u32,
        height: h as u32,
        format: [PixelFormat::Rgb24, PixelFormat::Rgba32][fmt as usize - 1],
        mode: [
            RasterMode::Sextant,
            RasterMode::HalfBlock,
            RasterMode::Quadrant,
            RasterMode::Braille,
            RasterMode::Ascii,
            RasterMode::Shape,
            RasterMode::Mosaic,
        ][mode as usize - 1],
        fit: [ScaleFit::Contain, ScaleFit::Cover, ScaleFit::Stretch][fit as usize - 1],
        data: transfer_surface(data, fmt as u32),
    })
}

fn cell_fields(
    vm: &mut Vm,
    cols: f64,
    rows: f64,
    mut data: registry::host::Session,
) -> Result<CellFrame, JsValue> {
    let [w, h, ..] = frame_fields(
        vm,
        OP_PRESENT_CELLS,
        cols,
        rows,
        data.extent(0).unwrap() as usize,
        [None, None, None],
    )?;
    Ok(CellFrame {
        cols: w as usize,
        rows: h as usize,
        data: transfer_surface(data, 0),
    })
}

fn capture_surface(raw: &[u8]) -> registry::host::Session {
    let mut data = surface_session();
    assert!(data.capture(0, raw).unwrap());
    data
}
fn transfer_surface(mut data: registry::host::Session, format: u32) -> Arc<[u8]> {
    let mut output = Arc::<[u8]>::from(vec![0; data.extent(0).unwrap() as usize]);
    assert!(
        data.transfer(0, format, Arc::get_mut(&mut output).unwrap())
            .unwrap()
    );
    output
}
