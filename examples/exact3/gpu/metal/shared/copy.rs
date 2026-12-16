// Run TextureCopy::encode against a recording Metal blit encoder.
#![allow(non_snake_case, unused_unsafe, dead_code)]
use std::cell::Cell;
type ProtocolObject<T> = T;
trait MTLBuffer {
    fn token(&self) -> usize;
}
trait MTLTexture {
    fn token(&self) -> usize;
}
struct Buffer;
struct Texture;
impl MTLBuffer for Buffer {
    fn token(&self) -> usize {
        1
    }
}
impl MTLTexture for Texture {
    fn token(&self) -> usize {
        2
    }
}
struct Rect {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}
struct MTLSize {
    width: usize,
    height: usize,
    depth: usize,
}
struct MTLOrigin {
    x: usize,
    y: usize,
    z: usize,
}
type Trace = [usize; 14];
trait MTLBlitCommandEncoder {
    fn record(&self, words: Trace);
    fn copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(
        &self,
        tex: &dyn MTLTexture,
        layer: usize,
        level: usize,
        at: MTLOrigin,
        size: MTLSize,
        buf: &dyn MTLBuffer,
        offset: usize,
        pitch: usize,
        image: usize,
    ) {
        self.record([
            1,
            tex.token(),
            layer,
            level,
            at.x,
            at.y,
            at.z,
            size.width,
            size.height,
            size.depth,
            buf.token(),
            offset,
            pitch,
            image,
        ]);
    }
    fn copyFromBuffer_sourceOffset_sourceBytesPerRow_sourceBytesPerImage_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
        &self,
        buf: &dyn MTLBuffer,
        offset: usize,
        pitch: usize,
        image: usize,
        size: MTLSize,
        tex: &dyn MTLTexture,
        layer: usize,
        level: usize,
        at: MTLOrigin,
    ) {
        self.record([
            2,
            buf.token(),
            offset,
            pitch,
            image,
            size.width,
            size.height,
            size.depth,
            tex.token(),
            layer,
            level,
            at.x,
            at.y,
            at.z,
        ]);
    }
}
impl MTLBlitCommandEncoder for Cell<Option<Trace>> {
    fn record(&self, words: Trace) {
        assert_eq!(self.replace(Some(words)), None);
    }
}
mod reference {
    use super::*;
    include!("copy_reference.rs");
}
macro_rules! observe {
    ($source:ident, $args:expr) => {{
        let [read, offset, pitch, layer, level, x, y, width, height] = $args;
        let encoder = Cell::new(None);
        $source::TextureCopy {
            buffer: &Buffer,
            texture: &Texture,
            offset,
            pitch,
            layer: layer as u32,
            level: level as u32,
            rect: Rect {
                x: x as u32,
                y: y as u32,
                width: width as u32,
                height: height as u32,
            },
        }
        .encode(&encoder, read != 0);
        encoder.get().unwrap()
    }};
}

fn inputs() -> impl Iterator<Item = [usize; 9]> {
    let mut seed = 0x405b_1d8d_8742_00d7usize;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let max = u32::MAX as usize;
    (0..32).flat_map(move |i| {
        let [o, p, l, m, x, y, w, h] = match i {
            0 => [0, 256, 0, 0, 0, 0, 1, 1],
            1 => [2_097_152, 4096, 3, 2, 1, 513, 1023, 8],
            2 => [usize::MAX, 1 << 33, max, 1, max, 0, 0, max],
            3 => [1 << 52, usize::MAX, 0, max, 1, max, max, 0],
            _ => [
                next(),
                next(),
                next() & max,
                next() & max,
                next() & max,
                next() & max,
                next() & max,
                next() & max,
            ],
        };
        [0, 1].map(|read| [read, o, p, l, m, x, y, w, h])
    })
}

fn main() {
    for args in inputs() {
        let output = observe!(reference, args);
        println!(
            "{}",
            args.into_iter()
                .chain(output)
                .map(|v| v.to_string())
                .collect::<Vec<_>>()
                .join("\t")
        );
    }
}
