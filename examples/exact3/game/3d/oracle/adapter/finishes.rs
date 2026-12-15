use crate::{bridge, Material, Override};

impl Override {
    pub fn apply(self, material: Material) -> Material {
        bridge::from_material(
            g3_native::g3_override_apply(&bridge::over(self), &bridge::material(material)).unwrap(),
        )
    }
}
include!("finish_table.rs");

#[cfg(test)]
#[path = "finishes_tests.rs"]
mod tests;
