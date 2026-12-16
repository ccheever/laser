fn fields(space: naga::AddressSpace, ty: &naga::TypeInner, size: u32, filtered: bool) -> [u32; 10] {
    use naga::{AddressSpace, ImageClass, TypeInner};
    let mut v = [0; 10];
    v[0] = match space {
        AddressSpace::Uniform => 1,
        AddressSpace::Storage { access } => {
            v[1] = access.bits();
            2
        }
        AddressSpace::Handle => 3,
        _ => 0,
    };
    match *ty {
        TypeInner::Image {
            dim,
            arrayed,
            class,
        } => {
            v[3] = dim as u32;
            v[4] = arrayed as u32;
            match class {
                ImageClass::Sampled { kind, multi } => {
                    v[2] = 1;
                    v[5] = multi as u32;
                    v[6] = kind as u32;
                }
                ImageClass::Depth { multi } => {
                    v[2] = 2;
                    v[5] = multi as u32;
                }
                ImageClass::Storage { format, access } => {
                    v[2] = 3;
                    v[6] = format as u32;
                    if v[0] == 3 {
                        v[1] = access.bits();
                    }
                }
                _ => (),
            }
        }
        TypeInner::Sampler { comparison } => {
            v[2] = 4;
            v[7] = comparison as u32;
        }
        _ => (),
    }
    v[8] = size;
    v[9] = filtered as u32;
    v
}
