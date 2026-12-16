trait StorageWord {
    fn raw(self) -> u32;
}
impl StorageWord for f32 {
    fn raw(self) -> u32 {
        self.to_bits()
    }
}
impl StorageWord for u8 {
    fn raw(self) -> u32 {
        self.into()
    }
}
impl StorageWord for u16 {
    fn raw(self) -> u32 {
        self.into()
    }
}
impl StorageWord for u32 {
    fn raw(self) -> u32 {
        self
    }
}
impl StorageWord for i32 {
    fn raw(self) -> u32 {
        self as u32
    }
}
