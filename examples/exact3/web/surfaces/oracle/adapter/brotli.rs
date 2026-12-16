// Only the foreign encoder and its I/O buffers live here.
fn compressed_size(bytes: &[u8], options: [u8; 2]) -> usize {
    let encoder = brotlic::BrotliEncoderOptions::new()
        .quality(brotlic::Quality::new(options[0].into()).unwrap())
        .window_size(brotlic::WindowSize::new(options[1].into()).unwrap())
        .build()
        .expect("brotli encoder options");
    let mut reader = brotlic::CompressorReader::with_encoder(encoder, bytes);
    std::io::copy(&mut reader, &mut std::io::sink()).unwrap().try_into().unwrap()
}

pub fn brotli_size(source: &str) -> usize {
    if source.len() >= u32::MAX as usize {
        let mut options = [0; 2];
        assert_eq!(surfaces::web_surfaces_brotli_size(&[], &mut [], &mut options).unwrap(), 0);
        return compressed_size(&emit_windows(source, 1 << 20), options);
    }
    let mut bytes = vec![0; source.len() + 1];
    let mut options = [0; 2];
    let n = surfaces::web_surfaces_brotli_size(source.as_bytes(), &mut bytes, &mut options).unwrap();
    compressed_size(&bytes[..usize::try_from(n).unwrap()], options)
}
