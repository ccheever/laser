use crate::{Seed, Seeds};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub(crate) fn tag(seeds: Seeds) -> u32 {
    if seeds.has(Seed::ChecksumsUnchecked) { 7 }
    else if seeds.has(Seed::ZeroDimension) { 8 }
    else if seeds.has(Seed::SixteenTruncated) { 9 }
    else { 0 }
}

pub fn crc32(parts: &[&[u8]]) -> u32 {
    parts.iter().fold(0, |crc, data| ab_bridge::ab_crc32(crc, data).unwrap())
}

pub fn paeth(a: u8, b: u8, c: u8) -> u8 {
    ab_bridge::ab_paeth(a, b, c).unwrap()
}

pub fn size(bytes: &[u8], seeds: Seeds) -> Result<[u32; 2], String> {
    let mut msg = [0; 160];
    let mut size = [0; 2];
    let n = ab_bridge::ab_size(bytes, tag(seeds), &mut size, &mut msg).unwrap();
    if n == 0 { Ok(size) } else { Err(String::from_utf8(msg[..n as usize].to_vec()).unwrap()) }
}

pub fn decode(bytes: &[u8], seeds: Seeds) -> Result<Image, String> {
    let mut msg = [0; 160];
    let mut info = [0; 5];
    let (mut idat, mut raw, mut rgba) = (Vec::new(), Vec::new(), Vec::new());
    loop {
        let status = ab_bridge::ab_png_decode(bytes, tag(seeds), &mut info, &mut idat,
                                              &mut raw, &mut rgba, &mut msg).unwrap();
        match status {
            0 => return Ok(Image { width: info[0], height: info[1], rgba }),
            256 => idat.resize(info[2] as usize, 0),
            257 => {
                raw.resize(info[3] as usize, 0);
                rgba.try_reserve_exact(info[4] as usize).map_err(|_| "does not fit in memory".to_string())?;
                rgba.resize(info[4] as usize, 0);
            }
            n => return Err(String::from_utf8(msg[..n as usize].to_vec()).unwrap()),
        }
    }
}
