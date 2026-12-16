#[allow(unsafe_code, dead_code, unused_imports)]
mod gc_root {
    #[link(name = "integration", kind = "static")]
    extern "C" {}
    include!(env!("GC_ROOT_ABI"));
}

macro_rules! number {
    ($name:ident, $of:ty, $row:ident, $write:ident, $read:ident, $shape:ident, $cmp:ident, $zero:ident, $inline:expr) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub struct $name(pub $of);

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
