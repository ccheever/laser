// Raw-bit interface identical to the shared K libm entry.
pub fn fmod(x: u64, y: u64) -> u64 {
    libm::fmod(f64::from_bits(x), f64::from_bits(y)).to_bits()
}
