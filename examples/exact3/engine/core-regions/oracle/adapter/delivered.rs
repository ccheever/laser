pub fn resource(body: &[u8]) -> Option<u32> {
    regions_k::ffi::cr_resource(body)
        .unwrap()
        .checked_sub(1)
        .and_then(|v| u32::try_from(v).ok())
}

pub fn own(body: &[u8]) -> bool {
    regions_k::ffi::cr_own(body, true).unwrap()
}

pub(crate) fn own_item_only(body: &[u8]) -> bool {
    regions_k::ffi::cr_own(body, false).unwrap()
}
