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
            code=>return Err(Fault::new(
                "A-model-picture",format!("KTX2 refused: {}",KTX_ERRORS[code as usize]),
                "export uncompressed top-left KTX2 with complete ASTC 4x4, ASTC 8x8, or BC7 mips for 256/512/1024"))
        }
    }
}
pub(crate) const KTX_ERRORS:&[&str]=&[
    "",
    "header shorter than 80 bytes",
    "bad KTX2 identifier",
    "unsupported VkFormat",
    "VkFormat sRGB/linear transfer does not match material slot",
    "typeSize must be 1 for block-compressed formats",
    "dimensions must be square 256, 512, or 1024",
    "must be a single-face non-array 2D texture",
    "mip chain must be complete down to 1x1",
    "supercompressionScheme must be 0 (uncompressed)",
    "supercompression global data must be empty",
    "truncated level index",
    "invalid DFD section bounds",
    "DFD totalSize mismatch",
    "DFD transferFunction disagrees with sRGB/linear",
    "non-zero DFD offset with zero length",
    "invalid KVD section bounds",
    "truncated KVD entry length",
    "KVD entry exceeds KVD section",
    "KVD key missing NUL terminator",
    "KTXorientation must be top-left (`rd`)",
    "KVD padding exceeds KVD section",
    "non-zero KVD offset with zero length",
    "mip level byte length does not match expected block layout",
    "mip level overlaps header or level index",
    "mip level offset overflow",
    "mip level extends past end of file",
    "assembled mip chain failed EXAR validation",
];
