use icu_provider::buf::{BufferFormat, BufferMarker};
use icu_provider::prelude::*;
use intl_abi::blob::*;

fn hash(marker: DataMarkerInfo) -> u32 {
    u32::from_be_bytes(marker.id.hashed().to_bytes())
}

pub(crate) fn extent(used: usize, additional: usize) -> Result<usize, String> {
    let n = intl_extent(used.try_into().unwrap(), additional.try_into().unwrap()).unwrap();
    n.try_into()
        .map_err(|_| "Intl slice limit exceeded".to_owned())
}

// The Rust insertion API is infallible. Preserve a refusal until finish.
pub struct BlobBuilder(Result<Vec<u8>, String>);
impl Default for BlobBuilder {
    fn default() -> Self {
        Self::new()
    }
}
impl BlobBuilder {
    pub fn new() -> Self {
        let mut dst = vec![0; 10];
        assert_eq!(intl_init(&mut dst).unwrap(), 10);
        Self(Ok(dst))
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
        let Ok(frame) = &self.0 else { return };
        self.0 = (|| {
            let mut capacity = frame.len();
            for size in [locale.len(), attr.len(), bytes.len(), 64] {
                extent(0, size)?;
                capacity = capacity
                    .saturating_add(size)
                    .min(u32::MAX.try_into().unwrap());
            }
            let mut next = Vec::new();
            next.try_reserve_exact(capacity)
                .map_err(|_| "Intl allocation failed".to_owned())?;
            next.resize(capacity, 0);
            let n = intl_insert(
                frame,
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
            next.truncate(
                n.try_into()
                    .map_err(|_| "rejected builder operation".to_owned())?,
            );
            Ok(next)
        })();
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
        self.0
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
        extent(0, bytes.len())?;
        let n = intl_decode(bytes, &mut []).unwrap();
        if n < 0 {
            return Err(ERRORS[usize::try_from(-n - 1).unwrap()].into());
        }
        let mut index = vec![0; usize::try_from(n).unwrap()];
        assert_eq!(intl_decode(bytes, &mut index).unwrap(), n);
        Ok(Self {
            bytes: bytes.to_vec(),
            index,
        })
    }

    pub fn marker_count(&self) -> usize {
        self.index[1].try_into().unwrap()
    }
    pub fn unique_payload_count(&self) -> usize {
        self.index[0].try_into().unwrap()
    }

    pub fn marker_byte_breakdown(&self) -> Vec<(String, usize, usize)> {
        let mut rows = vec![0; 2 * self.marker_count()];
        let mut seen = vec![0; self.unique_payload_count()];
        assert!(intl_breakdown(&self.bytes, &self.index, &mut seen, &mut rows).unwrap());
        rows.chunks_exact(2)
            .map(|r| {
                let mut hex = [0; 8];
                assert_eq!(
                    intl_hash_text((r[0] >> 32).try_into().unwrap(), &mut hex).unwrap(),
                    8
                );
                (
                    String::from_utf8(hex.into()).unwrap(),
                    (r[0] & u64::from(u32::MAX)).try_into().unwrap(),
                    r[1].try_into().unwrap(),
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
        let start = usize::try_from(m[0]).unwrap();
        let end = usize::try_from(m[0] + m[1]).unwrap();
        let bytes = &self.bytes[start..end];
        Ok(DataResponse {
            payload: DataPayload::from_owned_buffer(bytes.into()),
            metadata,
        })
    }
}
