        // Rust supplies type identity and converts the ABI word. The
        // scalar wire grammar does not depend on schema evolution.
        fn codec<G: Game>() -> Option<u32> {
            use std::any::TypeId;
            let ty = TypeId::of::<G::Args>();
            [TypeId::of::<()>(), TypeId::of::<bool>(), TypeId::of::<u32>(),
             TypeId::of::<u64>(), TypeId::of::<f32>(), TypeId::of::<f64>()]
                .iter().position(|&id| id == ty).map(|i| i as u32)
        }
        fn encode<G: Game>(a: &dyn Any, w: &mut Writer) {
            let Some(tag) = codec::<G>() else { return args::<G>(a).encode(w); };
            let bits = match tag {
                0 => 0,
                1 => u64::from(*a.downcast_ref::<bool>().unwrap()),
                2 => u64::from(*a.downcast_ref::<u32>().unwrap()),
                3 => *a.downcast_ref::<u64>().unwrap(),
                4 => u64::from(a.downcast_ref::<f32>().unwrap().to_bits()),
                5 => a.downcast_ref::<f64>().unwrap().to_bits(),
                _ => unreachable!(),
            };
            let mut raw = [0; 8];
            let n = k::gc_history_encode(tag, bits, &mut raw).unwrap() as usize;
            w.raw(&raw[..n]);
        }
        fn decode<G: Game>(bytes: &[u8], wire: &Wire) -> Result<Rc<dyn Any>, DecodeError> {
            if let Some(tag) = codec::<G>() {
                let r = k::gc_history_decode(tag, bytes).unwrap();
                let at = r.at as usize;
                match r.code {
                    0 => (),
                    1 => return Err(DecodeError::End { at }),
                    2 => return Err(DecodeError::Invalid { at, what: if r.why == 1 { "a bool" }
                                                                     else { "the end of the value" } }),
                    _ => unreachable!(),
                }
                let bits = r.ty;
                let value: Rc<dyn Any> = match tag {
                    0 => Rc::new(()),
                    1 => Rc::new(bits != 0),
                    2 => Rc::new(bits as u32),
                    3 => Rc::new(bits),
                    4 => Rc::new(f32::from_bits(bits as u32)),
                    5 => Rc::new(f64::from_bits(bits)),
                    _ => unreachable!(),
                };
                return Ok(value);
            }
