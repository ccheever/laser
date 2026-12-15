pub(super) fn check_owner_clearance(a: &[Attr]) -> Result<(), LowerError> {
    crate::attribute_projection::check_attr(a, cl_ffi::cl_check_owner_clearance)
}
pub(super) fn check_layout_pan(a: &[Attr]) -> Result<(), LowerError> {
    crate::attribute_projection::check_attr(a, cl_ffi::cl_check_layout_pan)
}
