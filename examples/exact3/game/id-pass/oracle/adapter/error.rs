
// Preserve the Rust enum at the boundary. Geometry message storage must live
// for the process because InvalidGeometry exposes a &'static str.
pub(crate) fn value(e:laser_k::IdpError, text:&str, formats:&[Format])->Result<u32,IdError>{
    let producer=||text[e.offset as usize..(e.offset+e.length) as usize].to_owned();
    let id=e.a as u32;
    Err(match e.tag {
        0=>return Ok(id),
        1=>IdError::ZeroId,
        2=>IdError::IdOverflow(id),
        3=>IdError::CorruptBackgroundAlpha,
        4=>IdError::CorruptAlpha{id,alpha:e.b as u8},
        5=>IdError::WhiteSentinel,
        6=>IdError::OverlappingBase{producer:producer(),base:id},
        7=>IdError::UnregisteredId(id),
        8=>IdError::TranslucentAttributed{id},
        9=>IdError::RangeExhausted{producer:producer()},
        10=>IdError::WrongFormat(formats[id as usize].clone()),
        11=>IdError::InvalidDimensions{width:id,height:e.b as u32},
        12=>IdError::ByteLengthMismatch{expected:e.a as usize,actual:e.b as usize},
        13=>IdError::StrideTooSmall{bytes_per_row:e.a as usize,min_row:e.b as usize},
        14=>IdError::ViewportMismatch{buffer:[id,e.b as u32],report:[e.c,e.d]},
        15=>{
            static MSG:[std::sync::OnceLock<String>;10]=[const {std::sync::OnceLock::new()};10];
            IdError::InvalidGeometry(MSG[id as usize].get_or_init(||{
                let mut buf=[0;64];
                let len=laser_k::idp_geometry_message(id,&mut buf).unwrap();
                std::str::from_utf8(&buf[..len as usize]).unwrap().to_owned()
            }))
        }
        16=>IdError::BakedShaderRequired,
        _=>unreachable!()
    })
}
pub(crate) fn compact(code:u64)->Result<u32,IdError>{
    value(laser_k::idp_result(code,0).unwrap(),"",&[])
}
