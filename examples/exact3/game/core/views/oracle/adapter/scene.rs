impl ViewTick<'_> {
    /// A closed game supplies the private look's lossless word codec.
    #[doc(hidden)]
    pub fn views_resize<L: Look>(&mut self, pack: fn(u32) -> L, unpack: fn(&L) -> u32) {
        let edge = self.anchor("edge");
        let top = self.safe_area().top;
        let scene = self.view.scene.get_or_insert_with(|| {
            let mut s = crate::scene::host::Session::new(1).unwrap();
            s.create(0).unwrap();
            s
        });
        let mut result = [0; 4];
        let status = scene.resize(0, edge.is_some(), edge.unwrap_or_default().x.to_bits(),
                                  top.to_bits(), &mut result).unwrap();
        assert_eq!(status, 1, "resize Scene refused its inputs");
        self.view.codec = Some(crate::looks::ViewsScalar::new(pack, unpack));
        self.instance(&result[0]).look(pack(result[1]));
        self.camera(Camera::new(crate::math::Pose::IDENTITY, Lens::orthographic(f32::from_bits(result[2]))));
    }
}
