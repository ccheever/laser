include!("adapter/binding.rs");

pub fn vectors() {
    use naga::{
        AddressSpace::*, ImageClass::*, ImageDimension::*, ScalarKind::*, StorageAccess as A,
        StorageFormat::*, TypeInner::*,
    };
    let emit = |space, ty, filtered| {
        let size = 4294967295;
        let v = fields(space, &ty, size, filtered);
        let result = match crate::reflect::binding_kind(space, &ty, size, filtered) {
            Ok((k, n)) => (n << 32) | (k as u64),
            Err(None) => 13,
            Err(Some(_)) => 14,
        };
        println!("binding {} {result}", crate::list(&v));
    };
    for space in [
        Private,
        Uniform,
        naga::AddressSpace::Storage { access: A::LOAD },
        naga::AddressSpace::Storage { access: A::STORE },
        naga::AddressSpace::Storage {
            access: A::LOAD | A::STORE,
        },
        naga::AddressSpace::Storage { access: A::all() },
    ] {
        emit(space, Sampler { comparison: false }, false);
    }
    for comparison in [true, false] {
        emit(Handle, Sampler { comparison }, false);
    }
    let image = |dim, arrayed, class, filtered| {
        emit(
            Handle,
            Image {
                dim,
                arrayed,
                class,
            },
            filtered,
        )
    };
    for kind in [Sint, Uint, Float, Bool] {
        for (dim, arrayed, multi, filtered) in [
            (D2, false, false, true),
            (D2, false, false, false),
            (D2, true, false, true),
            (D2, false, true, false),
            (D1, false, false, true),
        ] {
            image(dim, arrayed, Sampled { kind, multi }, filtered);
        }
    }
    for (arrayed, multi) in [(true, false), (false, true), (false, false)] {
        image(D2, arrayed, Depth { multi }, false);
    }
    for format in [Rgba16Float, R32Float, Rgba8Unorm, R8Uint] {
        for access in [A::LOAD, A::STORE, A::LOAD | A::STORE, A::empty()] {
            image(
                D2,
                false,
                naga::ImageClass::Storage { format, access },
                false,
            );
        }
    }
}
