pub fn ingest_ktx2(bytes:&[u8],expected_srgb:bool)->Result<(Encoding,Vec<u8>),Fault>{
    let mut info=[0;2];
    let mut record=Vec::new();
    loop {
        match ab_bridge::ab_ingest_ktx2(bytes,expected_srgb,&mut info,&mut record).unwrap() {
            0 => {
                use Encoding::*;
                return Ok(([Rgba8,Astc4x4,Astc8x8,Bc7][info[0] as usize],record))
            },
            254 => record.resize(info[1] as usize,0),
            code=>return Err(texture_fault(100+code,0,0,&[])),
        }
    }
}

pub(crate) fn texture_fault(code:u32,found:u32,expected:u32,reason:&[u8])->Fault{
    let (mut message,mut fix,mut ends)=([0;192],[0;128],[0;2]);
    assert!(ab_bridge::ab_texture_fault(code,found,expected,reason,&mut message,&mut fix,&mut ends).unwrap());
    Fault::new("A-model-picture",String::from_utf8(message[..ends[0]as usize].to_vec()).unwrap(),
        std::str::from_utf8(&fix[..ends[1]as usize]).unwrap())
}
