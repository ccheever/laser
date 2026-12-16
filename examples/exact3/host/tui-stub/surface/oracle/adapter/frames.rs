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
    // Every recognized spelling is shorter than one page. For a long
    // invalid option, keep the prefix for K to identify the first error.
    let values = opts.each_ref().map(|s| s.as_deref().unwrap_or(""));
    let [fmt, mode, fit] =
        values.map(|s| &s.as_bytes()[..s.floor_char_boundary(PAGE.min(s.len()))]);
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
        dst.truncate(len as usize);
        if let Some(value) = values.into_iter().find(|s| s.len() >= PAGE - 3) {
            let cut = value.floor_char_boundary(value.len().min(PAGE));
            let start = dst.iter().position(|&b| b == b'`').unwrap() + 1;
            if dst[start..dst.len() - 1] == value.as_bytes()[..cut] {
                let end = dst.pop().unwrap();
                dst.extend_from_slice(&value.as_bytes()[cut..]);
                dst.push(end);
            }
        }
        return Err(make_err(vm, std::str::from_utf8(&dst).unwrap()));
    }
    Ok(frame)
}

fn pixel_fields(
    vm: &mut Vm,
    width: f64,
    height: f64,
    data: Snapshot,
    opts: [Option<String>; 3],
) -> Result<PixelFrame, JsValue> {
    let [w, h, fmt, mode, fit] =
        frame_fields(vm, OP_PRESENT_PIXELS, width, height, data.size, opts)?;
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

fn cell_fields(vm: &mut Vm, cols: f64, rows: f64, data: Snapshot) -> Result<CellFrame, JsValue> {
    let [w, h, ..] = frame_fields(
        vm,
        OP_PRESENT_CELLS,
        cols,
        rows,
        data.size,
        [None, None, None],
    )?;
    Ok(CellFrame {
        cols: w as usize,
        rows: h as usize,
        data: transfer_surface(data, 0),
    })
}

const PAGE: usize = 64 * 1024;
struct Snapshot {
    size: usize,
    parts: Vec<registry::host::Session>,
}

fn capture_surface(raw: &[u8]) -> Snapshot {
    let mut parts = Vec::new();
    let mut size = 0;
    for page in raw.chunks(PAGE) {
        let mut data = surface_session();
        assert!(data.capture(0, page).unwrap());
        size += data.extent(0).unwrap() as usize;
        parts.push(data);
    }
    Snapshot { size, parts }
}
fn transfer_surface(data: Snapshot, format: u32) -> Arc<[u8]> {
    let mut output = Arc::<[u8]>::from(vec![0; data.size]);
    let dst = Arc::get_mut(&mut output).unwrap();
    for (mut part, page) in data.parts.into_iter().zip(dst.chunks_mut(PAGE)) {
        assert!(part.transfer(0, format, page).unwrap());
    }
    output
}
