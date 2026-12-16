use port_canvas::ffi;
#[derive(Debug)]
struct PathData {
    bytes: Vec<u8>,
    outline: [u32; 12],
    cursor: [f64; 4],
    #[cfg(test)]
    copied_segments: usize,
}
impl Clone for PathData {
    fn clone(&self) -> Self {
        let mut copy = Self {
            bytes: vec![0;self.bytes.len()],
            outline: [0;12],
            cursor: [0.;4],
            #[cfg(test)]
            copied_segments: self.copied_segments,
        };
        assert!(ffi::canvas_path_snapshot(&self.bytes, &self.outline, &self.cursor,
                                         &mut copy.bytes, &mut copy.outline, &mut copy.cursor).unwrap());
        copy
    }
}
impl Default for PathData {
    fn default() -> Self {
        let mut bytes = vec![0; 8];
        assert_eq!(ffi::canvas_writer_new(&mut bytes).unwrap(), 8);
        Self {
            bytes,
            outline: [0; 12],
            cursor: [0.; 4],
            #[cfg(test)]
            copied_segments: 0,
        }
    }
}
impl PathData {
    fn publish(&mut self, result: u64, args: &[f64]) -> Result<(), DomException> {
        assert_ne!(result as u32, 0);
        self.bytes.truncate(result as u32 as usize);
        let status = (result >> 32) as u32;
        if status == 0 {
            return Ok(());
        }
        // base_display writes up to 350 bytes plus a name and punctuation.
        let mut out = [0; 448];
        let n = ffi::canvas_path_error(status, args, &mut out).unwrap() as usize;
        let (name, message) = std::str::from_utf8(&out[..n]).unwrap().split_once('\0').unwrap();
        let name = match name {
            "TypeError" => "TypeError",
            "RangeError" => "RangeError",
            "IndexSizeError" => "IndexSizeError",
            _ => unreachable!(),
        };
        throw(name, message)
    }
}
impl Path2d {
    fn step(&self, op: u32, args: &[f64]) -> Result<(), DomException> {
        let mut lock = self.d();
        let d = &mut *lock;
        let n = d.bytes.len();
        d.bytes.resize(n + 512, 0);
        let r = ffi::canvas_path_step(
            &mut d.bytes,
            u32::try_from(n).expect("path offset exceeds u32"),
            op,
            args,
            &mut d.cursor,
            &mut d.outline,
        )
        .unwrap();
        d.publish(r, args)
    }
    /// Add an independent snapshot of a path.
    pub fn add_path(&self, path: &Path2d) {
        self.add_path_with_transformation(path, &Matrix::IDENTITY)
            .unwrap()
    }
    /// Append transformed segments, including self-addition.
    pub fn add_path_with_transformation(
        &self,
        path: &Path2d,
        m: &Matrix,
    ) -> Result<(), DomException> {
        let source = path.d().clone();
        let mut lock = self.d();
        let d = &mut *lock;
        let n = d.bytes.len();
        d.bytes.resize(n + source.bytes.len(), 0);
        let r = ffi::canvas_path_append(
            &mut d.bytes,
            u32::try_from(n).expect("path offset exceeds u32"),
            &m.operands(),
            &source.bytes,
            &source.outline,
            &mut d.cursor,
            &mut d.outline,
        )
        .unwrap();
        d.publish(r, &[])
    }
    /// Start a subpath.
    pub fn move_to(&self, x: f64, y: f64) {
        self.step(41, &[x, y]).unwrap()
    }
    /// Append a line.
    pub fn line_to(&self, x: f64, y: f64) {
        self.step(42, &[x, y]).unwrap()
    }
    /// Append a quadratic.
    pub fn quadratic_curve_to(&self, a: f64, b: f64, x: f64, y: f64) {
        self.step(43, &[a, b, x, y]).unwrap()
    }
    /// Append a cubic.
    pub fn bezier_curve_to(&self, a: f64, b: f64, c: f64, d: f64, x: f64, y: f64) {
        self.step(44, &[a, b, c, d, x, y]).unwrap()
    }
    /// Close the current subpath.
    pub fn close_path(&self) {
        self.step(45, &[]).unwrap()
    }
    /// Append a rectangle.
    pub fn rect(&self, x: f64, y: f64, w: f64, h: f64) {
        self.step(90, &[x, y, w, h]).unwrap()
    }
    /// Append an ellipse.
    pub fn ellipse_with_anticlockwise(
        &self,
        x: f64,
        y: f64,
        rx: f64,
        ry: f64,
        r: f64,
        s: f64,
        e: f64,
        ac: bool,
    ) -> Result<(), DomException> {
        self.step(95, &[x, y, rx, ry, r, s, e, ac as u8 as f64])
    }
    /// Append a circular arc.
    pub fn arc_with_anticlockwise(
        &self,
        x: f64,
        y: f64,
        r: f64,
        s: f64,
        e: f64,
        ac: bool,
    ) -> Result<(), DomException> {
        self.ellipse_with_anticlockwise(x, y, r, r, 0., s, e, ac)
    }
    /// Append a clockwise arc.
    pub fn arc(&self, x: f64, y: f64, r: f64, s: f64, e: f64) -> Result<(), DomException> {
        self.arc_with_anticlockwise(x, y, r, s, e, false)
    }
    /// Append a tangent arc.
    pub fn arc_to(&self, x: f64, y: f64, u: f64, v: f64, r: f64) -> Result<(), DomException> {
        self.step(96, &[x, y, u, v, r])
    }
    /// Append a rounded rectangle.
    pub fn round_rect_with_radii(
        &self,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
        r: &[Radius],
    ) -> Result<(), DomException> {
        let mut a = vec![x, y, w, h];
        for pair in r {
            a.extend([pair.x, pair.y]);
        }
        self.step(97, &a)
    }
}
impl Context2d {
    fn paint_path(&self, path: &Path2d, op: Op, operands: &[f64]) {
        let mut g = self.g();
        let d = path.d();
        let mut bytes = vec![0; d.bytes.len() + 32];
        let n = ffi::canvas_detached_paint(
            &d.bytes,
            &d.outline,
            &g.state.transform.operands(),
            op as u32,
            operands,
            !g.state.dash.is_empty(),
            g.paints(),
            &mut bytes,
        )
        .unwrap();
        assert_ne!(n, 0);
        for r in crate::list::records(&bytes[..n as usize]).unwrap() {
            g.op(r.op, &r.operands().collect::<Vec<_>>());
        }
    }
