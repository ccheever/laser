use laser_style as k;
fn packed(v: &GridLine) -> (u32, u32, &str) {
    fn signed(v: i16) -> u32 {
        (u32::from(v < 0) << 31) | u32::from(v.unsigned_abs())
    }
    match v {
        GridLine::Auto => (0, 0, ""),
        GridLine::Line(n) => (1, signed(*n), ""),
        GridLine::NamedLine(s, n) => (2, signed(*n), s),
        GridLine::Span(n) => (3, *n as u32, ""),
        GridLine::NamedSpan(s, n) => (4, *n as u32, s),
    }
}
fn code(s: &str, mode: u32) -> u32 {
    k::ks_grid_words(s.as_bytes(), mode, &mut vec![0; s.len().saturating_mul(3).saturating_add(3).min(u32::MAX as usize)]).unwrap()
}
fn check_auto_flow(s: &str) -> Option<GridAutoFlow> {
    GridAutoFlow::from_wire(code(s, 0).checked_sub(1)? as u8)
}
fn check_justify_items(s: &str) -> Option<JustifyItems> {
    JustifyItems::from_wire(code(s, 1).checked_sub(1)? as u8)
}
fn valid_grid_ident(s: &str) -> bool {
    k::ks_grid_ident(s.as_bytes()).unwrap()
}
fn placement_tokens(text: &str) -> Option<(GridLine, GridLine)> {
    let mut data = vec![0; text.len().saturating_mul(3).saturating_add(3).min(u32::MAX as usize)];
    let mut v = [0; 8];
    if !k::ks_grid_read_placement(text.as_bytes(), &mut data, &mut v).unwrap() {
        return None;
    }
    let one = |i: usize| {
        let magnitude = v[i + 1] as u16;
        let line = if v[i + 1] >> 31 == 0 {
            magnitude as i16
        } else {
            -(magnitude as i16)
        };
        let start = v[i + 2] as usize;
        let name = || String::from_utf8(data[start..start + v[i + 3] as usize].to_vec()).unwrap();
        match v[i] {
            0 => GridLine::Auto,
            1 => GridLine::Line(line),
            2 => GridLine::NamedLine(name(), line),
            3 => GridLine::Span(magnitude),
            4 => GridLine::NamedSpan(name(), magnitude),
            _ => unreachable!(),
        }
    };
    Some((one(0), one(4)))
}
fn css(mut write: impl FnMut(&mut [u8]) -> u64) -> String {
    let mut bytes = vec![0; 64];
    let n = write(&mut bytes) as usize;
    if n > bytes.len() {
        bytes.resize(n, 0);
        assert_eq!(n, write(&mut bytes) as usize)
    }
    bytes.truncate(n);
    String::from_utf8(bytes).unwrap()
}
fn placement_css(a: &GridLine, b: &GridLine) -> String {
    let (left, x, first) = packed(a);
    let (right, y, last) = packed(b);
    css(|dst| k::ks_grid_css(left, x, right, y, first.as_bytes(), last.as_bytes(), dst).unwrap())
}
fn css_ident(s: &str) -> String {
    css(|dst| k::ks_grid_identifier(s.as_bytes(), dst).unwrap())
}
impl GridPlacement {
    pub fn parse(text:&str)->Option<Self>{Self::check(text)}
    fn check(text:&str)->Option<Self>{
        let (start,end)=placement_tokens(text)?;
        Some(Self::from_lines(start,end))
    }
    pub fn from_lines(start:GridLine,end:GridLine)->Self{Self{start,end}}
    pub fn css(&self)->String{placement_css(&self.start,&self.end)}
    pub fn is_valid(&self)->bool{
        let (a,x,first)=packed(&self.start);
        let (b,y,last)=packed(&self.end);
        k::ks_grid_pair(a,x,b,y,first.as_bytes(),last.as_bytes(),&mut [Default::default();2]).unwrap().valid!=0
    }
}
