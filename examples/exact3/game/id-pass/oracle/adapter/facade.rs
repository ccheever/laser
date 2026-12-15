// Public Rust names forward to the five K-backed ABI adapters.
#![forbid(unsafe_code)]
mod buffer;
mod encoding;
mod geometry;
mod gpu_frame;
mod table;
pub use buffer::{audit_visibility, ExactCoverage, ExactVisibility, IdBuffer, OwnerRef, PickHit};
pub use encoding::{decode_id, encode_id, IdError, MAX_OBJECT_ID};
pub use geometry::{
    audit_geometry_visibility, build_geometry_id_frame, build_geometry_id_frame_with_shader,
    geometry_id_selection, geometry_id_vertex_layouts, rasterize_geometry_id, IdAlphaMask,
    IdDrawItem, IdScene, IdVertex, ID_GEOMETRY_WGSL,
};
pub use gpu_frame::{build_id_readback_frame, IdTargetSpec};
pub use table::{IdRecord, ProducerIdTable};
