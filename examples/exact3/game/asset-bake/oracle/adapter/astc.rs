use ab_bridge as k;

pub fn encode_void_extent(rgba: [u8; 4]) -> [u8; 16] {
    let mut out = [0; 16];
    assert!(k::ab_encode_void_extent(&rgba, &mut out).unwrap());
    out
}

pub fn encode_block_4x4(pixels: &[[u8; 4]; 16]) -> [u8; 16] {
    let mut out = [0; 16];
    assert!(k::ab_encode_block_4x4(pixels.as_flattened(), &mut out).unwrap());
    out
}

pub fn encode_image_4x4(rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
    let size = k::ab_encode_image_4x4(rgba, width, height, &mut []).unwrap();
    let mut out = vec![0; usize::try_from(size).unwrap()];
    assert_eq!(size, k::ab_encode_image_4x4(rgba, width, height, &mut out).unwrap());
    out
}

pub fn decode_block_4x4_reference(block: &[u8; 16]) -> Option<[[u8; 4]; 16]> {
    let mut out = [[0; 4]; 16];
    k::ab_decode_block_4x4_reference(block, out.as_flattened_mut()).unwrap().then_some(out)
}
