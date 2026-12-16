"""Retain the persistent tree and the type-specific shape renderer in Rust."""


def install(src, stock, replace, body):
    p = src/'paged.rs'
    t = p.read_text()
    t = replace(t, '                if !self.scan && matches!', '                        self.work.add(Count::RowMarksProbed', '''
                let shared = matches!((a,b), (Some(a), Some(b)) if Rc::ptr_eq(a,b));
                let n = a.or(b).unwrap();
                let count = crate::k::gs_paged_visit(shared, self.scan, base, self.len,
                    n.table.as_ref().map_or(0, |t| t.kind.rows as u32),
                    a.map_or(0, |p| p.children.len() as u32),
                    b.map_or(0, |p| p.children.len() as u32)).unwrap();
                if count == u32::MAX { return; }
                if n.table.is_some() {
                    for i in 0..count as usize {
''')
    t = replace(t, '                        if present[0] != present[1]', '\n                    }\n                } else {\n                    for i in 0..a', '''
                        let a = self.bytes[0].as_bytes();
                        let b = self.bytes[1].as_bytes();
                        let part = |s: &[u8]| s.len().min(32768);
                        let mut pos: usize = 0;
                        loop {
                            let l = &a[pos.min(a.len())..];
                            let r = &b[pos.min(b.len())..];
                            if crate::k::gs_paged_different(&l[..part(l)], &r[..part(r)],
                                present[0], present[1]).unwrap() {
                                (self.visit)(base + i as u32);
                                break;
                            }
                            if l.len().max(r.len()) <= 32768 { break; }
                            pos += 32768;
                        }
''')
    t = replace(t, '                    for i in 0..a', '                        self.walk(', '''
                    for i in 0..count as usize {
''')
    t = body(t, 'shape', '''
        let item = T::shape();
        #[cfg(debug_assertions)]
        let minimum = item.least();
        #[cfg(not(debug_assertions))]
        let minimum = 0;
        let mut text = [0; 128];
        let result = crate::k::gs_paged_schema(minimum, cfg!(debug_assertions), &mut text).unwrap();
        let size = result as u32 as usize;
        if size != 0 {
            static MESSAGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            let why = MESSAGE.get_or_init(|| std::str::from_utf8(&text[..size]).unwrap().to_owned());
            std::panic::panic_any(why.as_str());
        }
        Shape::Seq(Box::new(item), exact_game_data::Cap((result >> 32) as u32))''')
    p.write_text(t)
    p = 'paged_difference.rs'
    t = (stock/p).read_text()
    t = t.replace('format!("key {}: {}", paged_text(Some(key)), paged_text(value))',
                  'display(Some(paged_text(Some(key))), value.map(|v| paged_text(Some(v))))')
    t = t.replace('return "absent".into();', 'return display(None, None);')
    (src/p).write_text(t+'''
fn display(key: Option<String>, value: Option<String>) -> String {
    let mut tokens = [0;13];
    let n = crate::k::gs_paged_display(key.is_some(), value.is_some(), &mut tokens).unwrap();
    let mut out = String::new();
    for &token in &tokens[..n as usize] {
        match token {
            256 => out.push_str(key.as_ref().unwrap()),
            257 => out.push_str(value.as_ref().unwrap()),
            _ => out.push(char::from_u32(token).unwrap()),
        }
    }
    out
}
''')
