//! [inferred] Arm (d) packaging and caller adapter; see README for its trust boundary.
pub mod adapter;
pub mod digest;
pub mod elf_extractor;
pub mod elf_writer;
pub mod extractor;
mod json;
pub mod manifest;
pub mod writer;
pub mod linked {
    include!(concat!(env!("OUT_DIR"), "/image.rs"));
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod elf_tests;
