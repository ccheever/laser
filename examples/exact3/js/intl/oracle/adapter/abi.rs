pub mod blob {
    include!(concat!(env!("INTL_WORK"), "/format.rs"));
}
pub use blob as catalogue;
