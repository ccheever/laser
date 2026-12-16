mod parts {
    use super::k;
    include!(concat!(env!("EXACT_ORACLE"), "/adapter/parts.rs"));
}
mod k {
    include!(env!("LANE_ABI"));
}
mod wire {
    include!(concat!(env!("PAINT_ORACLE"), "/adapter/input.rs"));
}

struct Cursor<'a, 'b>(&'a [u8], &'b parts::Fields<'b>);
impl Cursor<'_, '_> {
    fn u(&mut self) -> u32 {
        let (v, tail) = self.0.split_at(4);
        self.0 = tail;
        u32::from_le_bytes(v.try_into().unwrap())
    }
    fn frame(&mut self) -> Frame {
        (
            f32::from_bits(self.u()),
            f32::from_bits(self.u()),
            f32::from_bits(self.u()),
            f32::from_bits(self.u()),
        )
    }
    fn text(&mut self) -> Option<String> {
        let n = self.u();
        if n == u32::MAX {
            return None;
        }
        let (v, tail) = self.0.split_at(n as usize);
        self.0 = tail;
        Some(String::from_utf8(self.1.expand(v)).unwrap())
    }
    fn tree(&mut self, parent: u32, left: &mut usize) -> Vec<Accessible> {
        let mut list = vec![];
        while *left != 0 && u32::from_le_bytes(self.0[4..8].try_into().unwrap()) == parent {
            *left -= 1;
            let node = self.u();
            let _ = self.u();
            let role = Role::of(self.u()).unwrap();
            let level = self.u();
            list.push(Accessible {
                node,
                role,
                level: (level != u32::MAX).then_some(level),
                platform_name: self.u() != 0,
                takes_input: self.u() != 0,
                reachable: self.u() != 0,
                frame: self.frame(),
                name: self.text().unwrap(),
                children: self.tree(node, left),
            });
        }
        list
    }
}
fn projection(s: &Snapshot, full: bool) -> Result<Read, String> {
    let mut fields = parts::Fields::default();
    let (rows, pool) = wire::input_with(s, |s| fields.lend(s, false));
    let colour = wire::colours(s);
    let mut buf = vec![0; (rows.len() * 2 + pool.len() + 256).min(u32::MAX as usize)];
    let revision = s.header.revision;
    let len = loop {
        let result = k::painted_read(revision, full, &rows, &pool, &colour, &mut buf).unwrap();
        if result == -1 {
            assert!(buf.len() < u32::MAX as usize, "K output exceeds one loan");
            buf.resize((buf.len() * 2).min(u32::MAX as usize), 0);
        } else if result == -4294967298 {
            let layout = std::alloc::Layout::array::<u32>(3 * (rows.len() / 100) + 1).unwrap();
            std::alloc::handle_alloc_error(layout);
        } else if result < 0 {
            buf.truncate((-result - 2) as usize);
            return Err(String::from_utf8(buf).unwrap());
        } else {
            break result as usize;
        }
    };
    let mut c = Cursor(&buf[..len], &fields);
    let mut left = rows.len() / 100;
    let accessibility = c.tree(u32::MAX, &mut left);
    assert_eq!(left, 0);
    let mut r = Read {
        revision,
        accessibility,
        display: vec![],
        covered: vec![],
        owned: vec![],
    };
    if full {
        for _ in 0..c.u() {
            r.covered.push(c.u())
        }
        for _ in 0..c.u() {
            r.owned.push((c.u(), c.u()))
        }
        while !c.0.is_empty() {
            let node = c.u();
            let rectangle = c.frame();
            let paint = (c.u() != 0).then(|| s.row::<Paint>(node).unwrap().0.to_owned());
            let heading = (c.u() != 0).then(|| s.row::<Heading>(node).unwrap().0.to_owned());
            let colour = (c.u() != 0).then(|| s.row::<TextColour>(node).unwrap().0.to_owned());
            let size = c.u();
            let font = (size != u32::MAX).then(|| Font::new(node, f32::from_bits(size)));
            let role = c.u();
            let flags = c.u();
            let drawn_by_role = Role::of(role).map(|role| RoleDrawing { role, flags });
            let clip = match c.u() {
                1 => Clip::Unclipped,
                2 => Clip::Rectangle(c.frame()),
                _ => Clip::Unspecified,
            };
            let text = c.text();
            r.display.push(Drawing {
                node,
                rectangle,
                paint,
                text,
                font,
                heading,
                colour,
                drawn_by_role,
                clip,
            });
        }
    }
    Ok(r)
}
pub fn read_accessibility(s: &Snapshot) -> Result<Vec<Accessible>, String> {
    projection(s, false).map(|r| r.accessibility)
}
pub fn read(s: &Snapshot) -> Result<Read, String> {
    projection(s, true)
}
impl Read {
    pub fn require_clips(&self) -> Result<(), String> {
        let tags = self
            .display
            .iter()
            .map(|d| match d.clip {
                Clip::Unspecified => 0,
                Clip::Unclipped => 1,
                Clip::Rectangle(_) => 2,
            })
            .collect::<Vec<_>>();
        let mut message = [0; 128];
        let n = k::painted_require(&tags, &mut message).unwrap();
        if n == 0 {
            Ok(())
        } else {
            Err(std::str::from_utf8(&message[..n as usize]).unwrap().into())
        }
    }
}
mod lines {
    include!(concat!(env!("PAINT_ORACLE"), "/adapter/lines.rs"));
}
impl Read {
    fn text(&self, tree: bool) -> String {
        let mut fields = parts::Fields::default();
        let src = lines::pack_with(self, tree, |s| fields.lend(s, true));
        let mut dst = vec![0; (src.len() * 2 + 128).min(u32::MAX as usize)];
        loop {
            let n = k::painted_text(tree, &src, &mut dst).unwrap();
            if n == -1 {
                assert!(dst.len() < u32::MAX as usize, "K output exceeds one loan");
                dst.resize((dst.len() * 2).min(u32::MAX as usize), 0);
                continue;
            }
            assert!(n >= 0);
            dst.truncate(n as usize);
            return String::from_utf8(fields.expand(&dst)).unwrap();
        }
    }
    pub fn accessibility_text(&self) -> String {
        self.text(true)
    }
    pub fn display_text(&self) -> String {
        self.text(false)
    }
}
