use port_vector::ffi;

fn shape_words(g: &Geometry) -> Vec<u32> {
    let (kind, mut words) = geometry(g);
    words.insert(0, kind);
    words
}

struct Tape<'a>(std::slice::Iter<'a, u32>);
impl Tape<'_> {
    fn word(&mut self) -> u32 {
        *self.0.next().unwrap()
    }
    fn f(&mut self) -> f32 {
        f32::from_bits(self.word())
    }
    fn paint(&mut self) -> Paint {
        let (tag, light, dark) = (self.word(), self.word(), self.word());
        match tag {
            0 => Paint::None,
            1 => Paint::Current,
            2 | 3 => Paint::Color { light, dark },
            4 => Paint::Row(u16::try_from(light).unwrap()),
            _ => unreachable!(),
        }
    }
    fn segments(&mut self) -> Vec<Seg> {
        (0..self.word())
            .map(|_| match self.word() {
                0 => Seg::Move(self.f(), self.f()),
                1 => Seg::Line(self.f(), self.f()),
                2 => Seg::Cubic(self.f(), self.f(), self.f(), self.f(), self.f(), self.f()),
                3 => Seg::Close,
                _ => unreachable!(),
            })
            .collect()
    }
    fn node(&mut self) -> Node {
        let p = self.word();
        let parent = (p != 65535).then_some(u16::try_from(p).unwrap());
        let k = self.word();
        let transform = (self.word() != 0).then(|| std::array::from_fn(|_| self.f()));
        let opacity = self.f();
        let shape = (k != 0).then(|| {
            let fill = self.paint();
            let fill_opacity = self.f();
            let even_odd = self.word() != 0;
            let stroke = self.paint();
            let width = self.f();
            let cap = [Cap::Butt, Cap::Round, Cap::Square][self.word() as usize];
            let join = [Join::Miter, Join::Round, Join::Bevel][self.word() as usize];
            let miter = self.f();
            let dashes = (0..self.word()).map(|_| self.f()).collect();
            let dash_offset = self.f();
            let stroke_opacity = self.f();
            let geometry = match k {
                1 => Geometry::Path(self.segments()),
                2 => Geometry::Ellipse {
                    cx: self.f(),
                    cy: self.f(),
                    rx: self.f(),
                    ry: self.f(),
                },
                3 => Geometry::Rect {
                    x: self.f(),
                    y: self.f(),
                    w: self.f(),
                    h: self.f(),
                    rx: self.f(),
                    ry: self.f(),
                },
                _ => unreachable!(),
            };
            Shape {
                geometry,
                fill,
                fill_opacity,
                even_odd,
                stroke,
                stroke_opacity,
                width,
                cap,
                join,
                miter,
                dashes,
                dash_offset,
            }
        });
        Node {
            parent,
            transform,
            opacity,
            shape,
        }
    }
    fn record(&mut self) -> Record {
        let flags = self.word();
        let align = match self.word() {
            0 => Align::None,
            n => Align::Fit(((n - 1) % 3) as u8, ((n - 1) / 3) as u8),
        };
        let (nn, nr) = (self.word(), self.word());
        let view_box = (flags & 1 != 0).then(|| std::array::from_fn(|_| self.f()));
        let label = (flags & 4 != 0).then(|| {
            String::from_utf8((0..self.word()).map(|_| self.word() as u8).collect()).unwrap()
        });
        let nodes = (0..nn).map(|_| self.node()).collect();
        let rows = (0..nr)
            .map(|_| Row {
                site: self.word(),
                what: [Dynamic::Fill, Dynamic::Stroke, Dynamic::Color][self.word() as usize],
            })
            .collect();
        assert_eq!(self.0.len(), 0);
        Record {
            view_box,
            align,
            slice: flags & 2 != 0,
            label,
            nodes,
            rows,
        }
    }
}
impl Geometry {
    pub fn segments(&self) -> Vec<Seg> {
        let g = shape_words(self);
        let mut out = vec![0; g.len() + 64];
        let n = ffi::vector_geometry_segments(&g, &mut out).unwrap();
        Tape(out[..n as usize].iter()).segments()
    }
}
pub fn encode(r: &Record) -> Vec<u8> {
    try_encode(r).expect("vector record exceeds binary wire limits")
}
pub fn try_encode(r: &Record) -> Result<Vec<u8>, String> {
    let input = record(r);
    let mut out = vec![0; 4 * input.len() + 128];
    let result = ffi::vector_encode_record(&input, &mut out).unwrap();
    if result as u32 != 0 {
        let n = result >> 32;
        assert!(n > 0);
        out.truncate(n as usize);
        return Err(String::from_utf8(out).unwrap());
    }
    out.truncate((result >> 32) as usize);
    Ok(out)
}
pub fn estimate_path_length(g: &Geometry) -> f32 {
    ffi::vector_estimate_path_length(&shape_words(g)).unwrap()
}
fn status(n: u32) -> Result<(), &'static str> {
    if n == 0 {
        Ok(())
    } else {
        Err(ERRORS[n as usize])
    }
}
pub fn check_dash_budget(g: &Geometry, dashes: &[f32]) -> Result<(), &'static str> {
    status(ffi::vector_check_dash_budget(estimate_path_length(g), dashes).unwrap())
}
pub fn validate_runtime_wire(bytes: &[u8]) -> Result<(), &'static str> {
    status(ffi::vector_validate_runtime_wire(wire_prefix(bytes)).unwrap())
}
pub fn decode_runtime(bytes: &[u8]) -> Result<Record, &'static str> {
    let mut buf = vec![0; bytes.len().min(65536) * 2 + 8192];
    let n = ffi::vector_decode_runtime(wire_prefix(bytes), &mut buf).unwrap();
    status(n as u32)?;
    Ok(Tape(buf[..(n >> 32) as usize].iter()).record())
}

pub(crate) fn from_tape(words: &[u32]) -> Record {
    Tape(words.iter()).record()
}
pub(crate) fn path_tape(words: &[u32]) -> Vec<Seg> {
    Tape(words.iter()).segments()
}
pub(crate) fn record(r: &Record) -> Vec<u32> {
    let (fit, x, y) = match r.align {
        Align::None => (0, 0, 0),
        Align::Fit(x, y) => (1, x as u32, y as u32),
    };
    let header = ffi::vector_RecordHeader {
        nodes: r.nodes.len().try_into().unwrap(),
        has_box: r.view_box.is_some() as u32,
        has_label: r.label.is_some() as u32,
        slice_mode: r.slice as u32,
        fit,
        x,
        y,
    };
    let rows: Vec<_> = r
        .rows
        .iter()
        .map(|r| ffi::vector_PaintRow {
            site: r.site,
            what: r.what as u32,
        })
        .collect();
    let label = r.label.as_deref().unwrap_or_default().as_bytes();
    let nodes = node_words(r);
    let mut tape = vec![0; 9 + label.len() + nodes.len() + 2 * rows.len()];
    let n = ffi::vector_pack_record(
        &header,
        &r.view_box.unwrap_or_default().map(f32::to_bits),
        label,
        &nodes,
        &rows,
        &mut tape,
    )
    .unwrap();
    assert_ne!(n, 0);
    tape.truncate(n as usize);
    tape
}

// The first byte beyond the format budget decides the result in K.
// No later data can change that decision, even for a field over 4 GiB.
fn wire_prefix(bytes: &[u8]) -> &[u8] {
    &bytes[..bytes.len().min(65537)]
}
