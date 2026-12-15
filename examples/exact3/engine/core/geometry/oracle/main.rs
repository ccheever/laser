use exact_core::layout_seam::{form_control_size, native_button_size, LayoutKind};
fn kinds() {
    let mut bytes = Vec::new();
    let pack = |size: [i32; 2]| (size[0] as u64) | ((size[1] as u64) << 32);
    bytes.extend(pack(native_button_size()).to_le_bytes());
    for parent in LayoutKind::ALL {
        bytes.extend([
            parent as u8,
            parent.is_form_control() as u8,
            parent.is_top_layer() as u8,
            parent.is_text() as u8,
            parent.is_table_part() as u8,
            parent.is_leaf() as u8,
        ]);
        bytes.extend(
            form_control_size(parent)
                .map_or(u64::MAX, pack)
                .to_le_bytes(),
        );
        for child in LayoutKind::ALL {
            bytes.push(parent.accepts_child(child) as u8);
        }
    }
    std::fs::write("kinds.bin", bytes).unwrap();
}
fn main() {
    kinds();
}
