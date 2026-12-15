use icu_provider::buf::{BufferFormat, BufferMarker};
use icu_provider::prelude::*;
use intl_abi::blob::*;

fn hash(marker: DataMarkerInfo) -> u32 {
    u32::from_be_bytes(marker.id.hashed().to_bytes())
}

pub struct BlobBuilder(Vec<u8>);
impl Default for BlobBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl BlobBuilder {
    pub fn new() -> Self {
        let mut dst = vec![0; 10];
        assert_eq!(intl_init(&mut dst).unwrap(), 10);
        Self(dst)
    }

    fn submit(
        &mut self,
        m: DataMarkerInfo,
        insert: bool,
        sum: Option<u64>,
        locale: &str,
        attr: &str,
        bytes: &[u8],
    ) {
        let mut next = vec![0; self.0.len() + locale.len() + attr.len() + bytes.len() + 64];
        let n = intl_insert(
            &self.0,
            hash(m),
            m.is_singleton,
            insert,
            sum.is_some(),
            sum.unwrap_or_default(),
            locale.as_bytes(),
            attr.as_bytes(),
            bytes,
            &mut next,
        )
        .unwrap();
        next.truncate(n.try_into().expect("rejected builder operation"));
        self.0 = next;
    }

    pub fn register_marker(&mut self, marker: DataMarkerInfo) {
        self.submit(marker, false, None, "", "", &[])
    }

    pub fn insert_entry(
        &mut self,
        marker: DataMarkerInfo,
        checksum: Option<u64>,
        locale: &str,
        attributes: &str,
        postcard_bytes: Vec<u8>,
    ) {
        self.submit(marker, true, checksum, locale, attributes, &postcard_bytes)
    }

    pub fn finish(self) -> Result<Vec<u8>, String> {
        Ok(self.0)
    }
}

pub struct PostcardBlobProvider {
    pub(crate) bytes: Vec<u8>,
    pub(crate) index: Vec<u32>,
}
impl PostcardBlobProvider {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        const ERRORS: [&str;6] = [
            "invalid icu.postcard magic header",
            "decode icu.postcard: Hit the end of buffer, expected more data",
            "decode icu.postcard: Found a varint that didn't terminate. Is the usize too big for this platform?",
            "decode icu.postcard: Found a bool that wasn't 0 or 1",
            "decode icu.postcard: Tried to parse invalid utf-8",
            "decode icu.postcard: Found an Option discriminant that wasn't 0 or 1",
        ];
        let n = intl_decode(bytes, &mut []).unwrap();
        if n < 0 {
            return Err(ERRORS[(-n - 1) as usize].into());
        }
        let mut index = vec![0; n as usize];
        assert_eq!(intl_decode(bytes, &mut index).unwrap(), n);
        Ok(Self {
            bytes: bytes.to_vec(),
            index,
        })
    }

    pub fn marker_count(&self) -> usize {
        self.index[1] as usize
    }
    pub fn unique_payload_count(&self) -> usize {
        self.index[0] as usize
    }

    pub fn marker_byte_breakdown(&self) -> Vec<(String, usize, usize)> {
        let mut rows = vec![0; 2 * self.marker_count()];
        let mut seen = vec![0; self.unique_payload_count()];
        assert!(intl_breakdown(&self.bytes, &self.index, &mut seen, &mut rows).unwrap());
        rows.chunks_exact(2)
            .map(|r| {
                let mut hex = [0; 8];
                assert_eq!(intl_hash_text((r[0] >> 32) as u32, &mut hex).unwrap(), 8);
                (
                    String::from_utf8(hex.into()).unwrap(),
                    r[0] as u32 as usize,
                    r[1] as usize,
                )
            })
            .collect()
    }
}
impl DynamicDataProvider<BufferMarker> for PostcardBlobProvider {
    fn load_data(
        &self,
        marker: DataMarkerInfo,
        req: DataRequest,
    ) -> Result<DataResponse<BufferMarker>, DataError> {
        let mut m = [0; 4];
        let mut resolved = [0; 64];
        match intl_load(
            &self.bytes,
            &self.index,
            hash(marker),
            req.id.locale.to_string().as_bytes(),
            req.id.marker_attributes.as_str().as_bytes(),
            req.metadata.attributes_prefix_match,
            marker.fallback_config.priority as u32,
            &mut resolved,
            &mut m,
        )
        .unwrap()
        {
            0 => {}
            1 => return Err(DataErrorKind::MarkerNotFound.with_req(marker, req)),
            2 => return Err(DataErrorKind::IdentifierNotFound.with_req(marker, req)),
            status => panic!("ABI status {status}"),
        }
        let mut metadata = DataResponseMetadata::default();
        if resolved[0] != 0 {
            let tag = std::ffi::CStr::from_bytes_until_nul(&resolved).unwrap();
            metadata.locale = Some(tag.to_str().unwrap().parse().unwrap());
        }
        metadata.buffer_format = Some(BufferFormat::Postcard1);
        metadata.checksum = (m[2] & 1 != 0).then_some(m[3]);
        let bytes = &self.bytes[m[0] as usize..(m[0] + m[1]) as usize];
        Ok(DataResponse {
            payload: DataPayload::from_owned_buffer(bytes.into()),
            metadata,
        })
    }
}
