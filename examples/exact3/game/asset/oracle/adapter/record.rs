use crate::{k, result};

pub(crate) fn rect_words(r: &Rect) -> [u32; 8] {
    [
        r.name as _,
        (r.name >> 32) as _,
        r.x,
        r.y,
        r.w,
        r.h,
        r.pivot[0] as _,
        r.pivot[1] as _,
    ]
}
pub(crate) fn rect_value(r: [u32; 8]) -> Rect {
    Rect {
        name: r[0] as u64 | ((r[1] as u64) << 32),
        x: r[2],
        y: r[3],
        w: r[4],
        h: r[5],
        pivot: [r[6] as _, r[7] as _],
    }
}
pub(crate) fn sampling(x: u32) -> Sampling {
    [Sampling::Nearest, Sampling::Linear][x as usize]
}
#[derive(Clone, Copy, Debug)]
pub struct PictureRecord<'a> {
    pub width: u32,
    pub height: u32,
    pub sampling: Sampling,
    pub border: u32,
    data: &'a [u8],
    info: [u32; 12],
}
fn open_picture(data: &[u8], seed: u32) -> Result<PictureRecord<'_>, Refused> {
    crate::count(data.len())?;
    let mut info = [0; 12];
    result(k::ga_picture(data, seed, &mut info).unwrap())?;
    Ok(PictureRecord {
        width: info[0],
        height: info[1],
        sampling: sampling(info[2]),
        border: info[3],
        data,
        info,
    })
}
pub fn picture(b: &[u8]) -> Result<PictureRecord<'_>, Refused> {
    open_picture(b, 0)
}
#[cfg(debug_assertions)]
pub fn picture_seeded(b: &[u8], s: ReadSeed) -> Result<PictureRecord<'_>, Refused> {
    open_picture(b, s as u32 + 1)
}
impl PictureRecord<'_> {
    // Public fields may have changed since the wire was opened.
    fn fields(&self) -> [u32; 12] {
        let mut info = self.info;
        info[..4].copy_from_slice(&[self.width, self.height, self.sampling as _, self.border]);
        info
    }
    pub fn frames(&self) -> u32 {
        k::ga_picture_frames(&self.info).unwrap()
    }
    fn lookup(&self, mode: u32, id: u64) -> Option<Rect> {
        let mut r = [0; 8];
        (k::ga_picture_rect(self.data, &self.fields(), mode, id, &mut r).unwrap() == 1)
            .then(|| rect_value(r))
    }
    pub fn rect(&self, i: u32) -> Option<Rect> {
        self.lookup(0, i.into())
    }
    pub fn named(&self, name: u64) -> Option<Rect> {
        self.lookup(1, name)
    }
    pub fn pixel_bytes(&self) -> usize {
        if cfg!(overflow_checks) && k::ga_pixel_overflow(self.width, self.height).unwrap() {
            panic!("attempt to multiply with overflow");
        }
        k::ga_pixel_bytes(self.width, self.height).unwrap() as usize
    }
    pub fn pixels_into(&self, dst: &mut [u8]) -> Result<(), Refused> {
        match k::ga_pixels(self.data, &self.fields(), 0, self.height, 2, &[], dst).unwrap() {
            841 if cfg!(overflow_checks) => panic!("attempt to multiply with overflow"),
            841 => Err(Refused::Length),
            842 => panic!(
                "copy_from_slice: source slice length ({}) does not match destination slice length ({})",
                k::ga_picture_body(self.data).unwrap(),
                dst.len()
            ),
            843 => panic!("chunk size must be non-zero"),
            code => result(code),
        }
    }
    pub fn row_into(&self, y: u32, above: Option<&[u8]>, dst: &mut [u8]) -> Result<(), Refused> {
        result(
            k::ga_pixels(
                self.data,
                &self.fields(),
                y,
                1,
                above.is_some() as _,
                above.unwrap_or_default(),
                dst,
            )
            .unwrap(),
        )
    }
}
pub fn palette(src: &[u8]) -> Option<Vec<[u8; 4]>> {
    let mut colours = [0; 256];
    let n = k::ga_palette(src, &mut colours).unwrap();
    Some(
        colours
            .get(..n as usize)?
            .iter()
            .map(|c| c.to_le_bytes())
            .collect(),
    )
}
pub fn write_picture(
    [w, h]: [u32; 2],
    sampling: Sampling,
    border: u8,
    cut: Cut,
    pixels: &[u8],
) -> Vec<u8> {
    crate::count(pixels.len()).expect("pixel bytes");
    if let Cut::Rects(r) = &cut {
        crate::capacity(r.len(), 32, 28).expect("rectangle bytes");
    }
    let (form, a, b, rects) = match cut {
        Cut::Grid { cols, rows } => (0, cols, rows, vec![]),
        Cut::Rects(r) => (
            1,
            crate::count(r.len()).expect("rectangle count"),
            0,
            r.iter().flat_map(rect_words).collect(),
        ),
    };
    let write = |dst: &mut [u8]| {
        k::ga_write_picture(
            w,
            h,
            sampling as _,
            border.into(),
            form,
            a,
            b,
            &rects,
            pixels,
            dst,
        )
        .unwrap()
    };
    let size = write(&mut []);
    if size == 0 { panic!("chunk size must be non-zero"); }
    if size == 1 { panic!("picture exceeds K byte capacity"); }
    let mut dst = vec![0; size as usize];
    write(&mut dst);
    assert!(picture(&dst).is_ok(), "a picture record the reader refuses");
    dst
}
#[derive(Clone, Copy, Debug)]
pub struct SoundRecord<'a> {
    pub rate: u32,
    pub channels: u32,
    pub packed: bool,
    data: &'a [u8],
}
fn open_sound(data: &[u8], seed: u32) -> Result<SoundRecord<'_>, Refused> {
    crate::count(data.len())?;
    let mut info = [0; 5];
    result(k::ga_sound(data, seed, &mut info).unwrap())?;
    Ok(SoundRecord {
        rate: info[0],
        channels: info[1],
        packed: info[2] != 0,
        data,
    })
}
#[cfg(debug_assertions)]
pub fn sound_seeded(b: &[u8], s: ReadSeed) -> Result<SoundRecord<'_>, Refused> {
    open_sound(b, s as u32 + 1)
}
impl SoundRecord<'_> {
    pub fn len(&self) -> usize {
        k::ga_samples(self.data, false).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        k::ga_sound_empty(self.data).unwrap()
    }
    pub fn frames(&self) -> u32 {
        k::ga_samples(self.data, true).unwrap()
    }
    pub fn samples_into(&self, dst: &mut [i16]) -> Result<(), Refused> {
        result(k::ga_pcm(self.data, k::pcm_output(dst)).unwrap())
    }
}
fn pcm(rate: u32, channels: u8, samples: &[i16], packed: u32) -> Vec<u8> {
    let src = k::pcm_bytes(samples);
    let mut dst = vec![0; crate::capacity(samples.len(), 2, 16).expect("sample size") as usize];
    assert!(
        result(k::ga_write_sound(rate, channels.into(), packed, src, &mut dst).unwrap()).is_ok(),
        "a sound record the reader refuses"
    );
    dst
}
pub fn write_sound(rate: u32, channels: u8, samples: &[i16]) -> Vec<u8> {
    pcm(rate, channels, samples, 0)
}
pub fn write_packed_sound(rate: u32, channels: u8, samples: &[i16]) -> Vec<u8> {
    pcm(rate, channels, samples, 1)
}

// The signature requires a permanent string. K supplies the bytes at
// each call. The same immutable text slot can then serve every borrower.
impl Refused {
    fn message(self, fix: bool) -> &'static str {
        use std::sync::OnceLock;
        static TEXT: [OnceLock<[u8; 96]>; 40] = [const { OnceLock::new() }; 40];
        let mut text = [0; 96];
        let code = 820 + self as u32;
        let len = if fix {
            k::ga_fix(code, &mut text)
        } else {
            k::ga_code(code, &mut text)
        }
        .unwrap();
        let slot = &TEXT[self as usize * 2 + usize::from(fix)];
        let stored = slot.get_or_init(|| text);
        assert_eq!(stored, &text);
        std::str::from_utf8(&stored[..len as usize]).unwrap()
    }
    pub fn code(self) -> &'static str {
        self.message(false)
    }
    pub fn fix(self) -> &'static str {
        self.message(true)
    }
}
