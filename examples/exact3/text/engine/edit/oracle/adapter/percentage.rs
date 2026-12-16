// Added only to the scratch layout module, beside its private fields.
impl AuthoredPercentage {
    pub fn te_edit_words(self) -> [u32; 3] {
        [self.coeff_lo, self.coeff_hi, self.exponent as u32]
    }
    pub fn te_edit_from_words([coeff_lo, coeff_hi, exp]: [u32; 3]) -> Self {
        Self {
            coeff_lo,
            coeff_hi,
            exponent: exp as i32,
        }
    }
}
