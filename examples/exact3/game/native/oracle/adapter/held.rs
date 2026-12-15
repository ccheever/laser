pub(crate) fn envelope(save: &[u8], settings: &[u8]) -> Vec<u8> {
    let n = gn::gn_envelope(save, settings, &mut []).unwrap();
    let mut bytes = vec![0; n as usize];
    assert_eq!(gn::gn_envelope(save, settings, &mut bytes).unwrap(), n);
    bytes
}

pub(crate) fn kept_parts(bytes: &[u8]) -> Result<(&[u8], &[u8]), String> {
    let [a,b,c]=kept_offsets(bytes)?;
    Ok((&bytes[a..b],&bytes[b..c]))
}
pub(crate) fn kept_offsets(bytes:&[u8])->Result<[usize;3],String>{
    let mut at = [0; 3];
    match gn::gn_parts(bytes, &mut at).unwrap() {
        0 => {
            let [a, b, c] = at.map(|x| x as usize);
            Ok([a,b,c])
        }
        1 => Err("the durable save has another format; fix: keep the blob the host wrote".into()),
        2 => Err("the durable save is cut short; fix: keep the blob the host wrote".into()),
        _ => unreachable!(),
    }
}

pub fn frame_metrics(rgba: &[u8], width: u32, height: u32) -> FrameMetrics {
    let mut bits = [0; 8];
    assert!(gn::gn_metrics(rgba, width, height, &mut bits).unwrap() == 0,
        "frame_metrics requires at least width * height * 4 RGBA bytes");
    let [mean_luma,p5,p50,p95,p99,clipped_pct,left_mean_luma,right_mean_luma] =
        bits.map(f32::from_bits);
    FrameMetrics {mean_luma,p5,p50,p95,p99,clipped_pct,left_mean_luma,right_mean_luma}
}

pub fn png(pixels: &[u8], [width, height]: [u32; 2], flipped: bool) -> Vec<u8> {
    let size = gn::gn_held_png(pixels,width,height,flipped,&mut []).unwrap();
    assert_ne!(size,0);
    let mut bytes=vec![0;size as usize];
    assert_eq!(gn::gn_held_png(pixels,width,height,flipped,&mut bytes).unwrap(),size);
    bytes
}
