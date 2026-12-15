use port_canvas::ffi;
fn image_error(bytes: &[u8]) -> DomException {
    let (tag, message) = std::str::from_utf8(bytes)
        .unwrap()
        .split_once(": ")
        .unwrap();
    let name = match tag {
        "IndexSizeError" => "IndexSizeError",
        "RangeError" => "RangeError",
        "InvalidStateError" => "InvalidStateError",
        "TypeError" => "TypeError",
        _ => unreachable!(),
    };
    DomException {
        name,
        message: message.to_owned(),
    }
}
impl ImageData {
    /// Allocate transparent pixels.
    pub fn new_with_sw(sw: u32, sh: u32) -> Result<ImageData, DomException> {
        let limit = (isize::MAX as u64).min(u32::MAX as u64);
        let result = ffi::canvas_image_size(sw.into(), sh.into(), false, limit).unwrap();
        let n = if result as u32 == 0 {
            (result >> 32) as usize + 1
        } else {
            160
        };
        let mut data = Vec::new();
        data.try_reserve_exact(n).map_err(|_| DomException {
            name: "RangeError",
            message: "Out of memory at ImageData creation.".into(),
        })?;
        data.resize(n, 0);
        let size =
            ffi::canvas_image_new(sw.into(), sh.into(), false, limit, &mut data).unwrap() as usize;
        assert!(size > 0);
        if data[0] == 1 {
            return Err(image_error(&data[1..size]));
        }
        data.remove(0);
        Ok(ImageData {
            width: sw,
            height: sh,
            data,
            color_space: ColorSpace::Srgb,
        })
    }
    /// Validate an existing pixel buffer.
    pub fn new_with_u8_clamped_array_and_sh(
        data: Vec<u8>,
        sw: u32,
        sh: Option<u32>,
    ) -> Result<ImageData, DomException> {
        let mut dst = [0; 144];
        let n = ffi::canvas_image_array(
            data.len() as u64,
            sw,
            sh.unwrap_or(0),
            sh.is_some(),
            &mut dst,
        )
        .unwrap() as usize;
        if dst[0] == 1 {
            return Err(image_error(&dst[1..n]));
        }
        let height = u32::from_le_bytes(dst[1..5].try_into().unwrap());
        Ok(ImageData {
            width: sw,
            height,
            data,
            color_space: ColorSpace::Srgb,
        })
    }
}
