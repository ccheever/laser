#[allow(unsafe_code, dead_code, unused_imports)]
mod gc_root {
    #[link(name = "integration", kind = "static")]
    extern "C" {}
    include!(env!("GC_ROOT_ABI"));
}

macro_rules! number {
    ($name:ident, $of:ty, $row:ident, $write:ident, $read:ident, $shape:ident, $cmp:ident, $zero:ident, $inline:expr) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(pub $of);

        impl std::fmt::Debug for $name {
            #[allow(deprecated)] // Formatter exposes the debug hex flags only here.
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                use std::fmt::Alignment;
                let align = match f.align() {
                    Some(Alignment::Left) => 1,
                    Some(Alignment::Center) => 2,
                    _ => 0,
                };
                let mut fill = [0; 4];
                let text = f.fill().encode_utf8(&mut fill);
                let width = f.width().unwrap_or(0);
                let mut small = [0u8; 128];
                let mut large;
                let dst: &mut [u8] = if width <= 20 {
                    &mut small
                } else {
                    large = vec![0; 64 + 4 * width];
                    &mut large
                };
                let n = gc_root::gc_integration_debug(
                    self.0 as u64, std::mem::size_of::<$of>() == 1, f.flags(),
                    width as u32, align, text.as_bytes(), dst
                ).unwrap();
                assert_ne!(n, 0);
                f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self(gc_root::$zero().unwrap().value)
            }
        }

        impl Ord for $name {
            fn cmp(&self, rhs: &Self) -> std::cmp::Ordering {
                let a = gc_root::$row { value: self.0 };
                let b = gc_root::$row { value: rhs.0 };
                gc_root::$cmp(a, b).unwrap().cmp(&0)
            }
        }

        impl PartialOrd for $name {
            fn partial_cmp(&self, rhs: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(rhs))
            }
        }

        impl data::Data for $name {
            fn encode(&self, w: &mut Writer) {
                let mut bytes = [0u8; 8];
                let n = gc_root::$write(gc_root::$row { value: self.0 }, &mut bytes).unwrap();
                w.raw(&bytes[..n as usize]);
            }

            fn decode(r: &mut Reader) -> Result<Self, DecodeError> {
                let rest = r.rest();
                let state = gc_root::$read(&rest[..rest.len().min(8)]).unwrap();
                if state.code == 1 {
                    return Err(DecodeError::End {
                        at: r.position() + state.at as usize,
                    });
                }
                assert_eq!(state.code, 0);
                r.take(state.pos as usize)?;
                Ok(Self(state.ty as $of))
            }

            fn shape() -> Shape {
                match gc_root::$shape().unwrap() {
                    1 => Shape::U8,
                    4 => Shape::U64,
                    _ => unreachable!(),
                }
            }
        }

        impl data::SavedField for $name {
            const INLINE: bool = $inline;
        }
    };
}
