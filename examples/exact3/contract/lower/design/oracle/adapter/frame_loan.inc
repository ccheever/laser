
impl Scope {
    /// Borrow frame contents in push order for the design test overlay.
    #[doc(hidden)]
    pub fn design_frames(&self) -> impl Iterator<Item=(bool,&[(String,Ref,Ty)])> {
        self.frames.iter().map(|f|(f.region,f.names.as_slice()))
    }
}
