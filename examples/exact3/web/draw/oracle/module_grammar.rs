// A seeded grammar of core modules for the drawer reader (R11). Each module
// is encoded directly in binary from the constructs `module::check` and
// `web_draw_module` read: every type form (plain, explicit rec group, final
// and non-final subtypes, struct, array, empty and two-type groups), typed
// and abstract reference parameters, imports, tables, tags, globals with i32,
// i64, float, reference, ref.i31 and extended constant initializers, exports of
// every kind under the drawer names, start, element, data count, code with
// locals and the three data segment forms, and custom sections at any
// position. The wasmparser validator decides which inputs are compared, as
// the adapter does before it calls K; the others are counted as skipped.

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len() as u64) as usize]
    }
}

fn uleb(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let b = (v & 127) as u8;
        v >>= 7;
        if v == 0 {
            out.push(b);
            return;
        }
        out.push(b | 128);
    }
}
fn sleb(out: &mut Vec<u8>, mut v: i64) {
    loop {
        let b = (v & 127) as u8;
        v >>= 7;
        if (v == 0 && b & 64 == 0) || (v == -1 && b & 64 != 0) {
            out.push(b);
            return;
        }
        out.push(b | 128);
    }
}
// A redundant but valid encoding: pad an i32 LEB to five bytes.
fn sleb_padded(out: &mut Vec<u8>, v: i32) {
    let v = v as i64;
    for i in 0..4 {
        out.push(((v >> (7 * i)) & 127) as u8 | 128);
    }
    out.push(((v >> 28) & 127) as u8);
}
fn name(out: &mut Vec<u8>, s: &[u8]) {
    uleb(out, s.len() as u64);
    out.extend_from_slice(s);
}
fn section(out: &mut Vec<u8>, id: u8, body: &[u8]) {
    out.push(id);
    uleb(out, body.len() as u64);
    out.extend_from_slice(body);
}

// Value types as encoded bytes. Typed references name an earlier type.
fn valtype(r: &mut Rng, types_before: usize) -> Vec<u8> {
    match r.below(12) {
        0..=3 => vec![0x7f],
        4 => vec![0x7e],
        5 => vec![0x7d],
        6 => vec![0x7c],
        7 => vec![*r.pick(&[0x70u8, 0x6f])],
        8 => vec![*r.pick(&[0x6c, 0x6e, 0x6d, 0x71, 0x72, 0x73])],
        9 => vec![0x63, *r.pick(&[0x70u8, 0x6f, 0x6c, 0x6e])],
        10 if types_before > 0 => {
            let mut v = vec![0x63];
            sleb(&mut v, r.below(types_before as u64) as i64);
            v
        }
        _ => vec![0x7f],
    }
}

// A default value of a (nullable or numeric) type.
fn default_value(out: &mut Vec<u8>, ty: &[u8]) {
    match ty[0] {
        0x7f => out.extend([0x41, 0]),
        0x7e => out.extend([0x42, 0]),
        0x7d => out.extend([0x43, 0, 0, 0, 0]),
        0x7c => out.extend([0x44, 0, 0, 0, 0, 0, 0, 0, 0]),
        0x63 => {
            out.push(0xd0);
            out.extend_from_slice(&ty[1..]);
        }
        b => out.extend([0xd0, b]),
    }
}

#[derive(Clone)]
struct FuncTy {
    params: Vec<Vec<u8>>,
    results: Vec<Vec<u8>>,
}
fn i32s(n: usize) -> Vec<Vec<u8>> {
    vec![vec![0x7f]; n]
}

struct Global {
    ty: Vec<u8>,
    mutable: bool,
}

// A constant i32 expression over earlier immutable i32 globals.
fn i32_expr(r: &mut Rng, out: &mut Vec<u8>, globals: &[Global], depth: u32) {
    let ints: Vec<usize> = (0..globals.len())
        .filter(|&i| globals[i].ty == [0x7f] && !globals[i].mutable)
        .collect();
    match r.below(if depth == 0 { 3 } else { 6 }) {
        0 | 1 => {
            out.push(0x41);
            let v = *r.pick(&[
                0i64, 8, 16, 120, 256, 1024, 4096, 65536, -1, -8, -2147483648, 2147483640, 9,
            ]);
            let v = if r.chance(40) { r.below(70000) as i64 } else { v };
            sleb(out, v as i32 as i64);
        }
        2 if !ints.is_empty() => {
            out.push(0x23);
            uleb(out, *r.pick(&ints) as u64);
        }
        2 => out.extend([0x41, 0x10]),
        _ => {
            i32_expr(r, out, globals, depth - 1);
            i32_expr(r, out, globals, depth - 1);
            out.push(*r.pick(&[0x6au8, 0x6b, 0x6c]));
        }
    }
}

fn global_init(r: &mut Rng, out: &mut Vec<u8>, ty: &[u8], globals: &[Global], funcs: u32) {
    match ty[0] {
        0x7f => i32_expr(r, out, globals, 2),
        0x7e => {
            let same: Vec<usize> = (0..globals.len())
                .filter(|&i| globals[i].ty == [0x7e] && !globals[i].mutable)
                .collect();
            if !same.is_empty() && r.chance(30) {
                out.push(0x23);
                uleb(out, *r.pick(&same) as u64);
            } else {
                out.push(0x42);
                sleb(out, *r.pick(&[0i64, -1, i64::MIN, i64::MAX, 1 << 40]));
            }
            if r.chance(30) {
                out.push(0x42);
                sleb(out, r.below(1000) as i64);
                out.push(*r.pick(&[0x7cu8, 0x7d, 0x7e]));
            }
        }
        0x7d => {
            out.push(0x43);
            out.extend((r.next() as u32).to_le_bytes());
        }
        0x7c => {
            out.push(0x44);
            out.extend(r.next().to_le_bytes());
        }
        0x70 if funcs > 0 && r.chance(50) => {
            out.push(0xd2);
            uleb(out, r.below(funcs as u64));
        }
        0x6c | 0x6d | 0x6e if r.chance(60) => {
            i32_expr(r, out, globals, 1);
            out.extend([0xfb, 0x1c]);
        }
        _ => default_value(out, ty),
    }
    out.push(0x0b);
}

pub struct Counts {
    pub generated: u64,
    pub skipped: u64,
    pub accepted: u64,
    pub refused: u64,
    pub different: u64,
    pub first: Option<(Vec<u8>, u64, String, String)>,
}

// One module. Returns the bytes and the page count passed to both sides.
pub fn module(r: &mut Rng, sig: &[u8], id: u32) -> (Vec<u8>, u64) {
    // Types: the four drawer shapes, then extras, in a random order.
    let mut tys = vec![
        FuncTy { params: vec![], results: i32s(1) },
        FuncTy { params: i32s(3), results: i32s(1) },
        FuncTy { params: i32s(4), results: i32s(1) },
        FuncTy { params: vec![], results: vec![] },
    ];
    for _ in 0..r.below(4) {
        let n = tys.len();
        let params = (0..r.below(4)).map(|_| valtype(r, n)).collect();
        let results = (0..r.below(3)).map(|_| valtype(r, n)).collect();
        tys.push(FuncTy { params, results });
    }
    // Shuffle, remembering where each drawer shape went. A typed reference
    // must name an earlier type, so extras stay after the four shapes.
    let mut order: Vec<usize> = (0..4).collect();
    for i in (1..4).rev() {
        order.swap(i, r.below(i as u64 + 1) as usize);
    }
    let mut slots = vec![0usize; tys.len()];
    let mut types: Vec<FuncTy> = Vec::new();
    for (place, &orig) in order.iter().enumerate() {
        slots[orig] = place;
        types.push(tys[orig].clone());
    }
    for orig in 4..tys.len() {
        slots[orig] = types.len();
        types.push(tys[orig].clone());
    }
    // A typed reference in an extra type named an index before the shuffle;
    // the shuffle only permutes the first four, so earlier indices stay
    // earlier.
    let mut type_sec = Vec::new();
    let gc_bad = r.chance(4);
    let gc_at = r.below(types.len() as u64 + 1) as usize;
    let mut count = types.len() as u64;
    if gc_bad {
        count += 1;
    }
    uleb(&mut type_sec, count);
    for (i, t) in types.iter().enumerate() {
        if gc_bad && i == gc_at {
            match r.below(6) {
                0 => type_sec.extend([0x5f, 0x00]),
                1 => type_sec.extend([0x5e, 0x7f, 0x00]),
                2 => type_sec.extend([0x50, 0x00, 0x60, 0x00, 0x00]),
                3 => type_sec.extend([0x4e, 0x02, 0x60, 0x00, 0x00, 0x60, 0x00, 0x00]),
                4 => type_sec.extend([0x4e, 0x00]),
                _ => type_sec.extend([0x4e, 0x01, 0x5f, 0x01, 0x7f, 0x01]),
            }
        }
        match r.below(10) {
            0 => type_sec.extend([0x4e, 0x01]),
            1 => type_sec.extend([0x4f, 0x00]),
            2 => type_sec.extend([0x4e, 0x01, 0x4f, 0x00]),
            _ => {}
        }
        type_sec.push(0x60);
        uleb(&mut type_sec, t.params.len() as u64);
        for p in &t.params {
            type_sec.extend(p);
        }
        uleb(&mut type_sec, t.results.len() as u64);
        for p in &t.results {
            type_sec.extend(p);
        }
    }
    if gc_bad && gc_at == types.len() {
        type_sec.extend([0x5f, 0x00]);
    }
    // A GC type inserted before others shifts their indices by one.
    let shift = |t: usize| if gc_bad && gc_at <= t { t + 1 } else { t };
    let type_of = |t: usize| &types[t];

    // Functions: layout, run or rgba, then extras, shuffled.
    let pixels = r.chance(25);
    let mut fn_types: Vec<usize> = Vec::new();
    let layout_ty = if r.chance(92) { slots[0] } else { r.below(types.len() as u64) as usize };
    fn_types.push(layout_ty);
    let out_ty = if r.chance(92) {
        slots[if pixels { 2 } else { 1 }]
    } else {
        r.below(types.len() as u64) as usize
    };
    fn_types.push(out_ty);
    let both = r.chance(4);
    if both {
        fn_types.push(slots[if pixels { 1 } else { 2 }]);
    }
    for _ in 0..r.below(3) {
        fn_types.push(r.below(types.len() as u64) as usize);
    }
    let void = slots[3];
    if r.chance(10) {
        fn_types.push(void);
    }
    let mut fn_order: Vec<usize> = (0..fn_types.len()).collect();
    for i in (1..fn_order.len()).rev() {
        fn_order.swap(i, r.below(i as u64 + 1) as usize);
    }
    // index_of[logical] = function index
    let mut index_of = vec![0usize; fn_types.len()];
    for (place, &logical) in fn_order.iter().enumerate() {
        index_of[logical] = place;
    }
    let funcs = fn_types.len() as u32;

    // Memory.
    let pages = *r.pick(&[1u64, 1, 1, 2, 17]);
    let memory = r.below(100);
    let mut mem_sec = Vec::new();
    let mut memories = 0;
    if memory < 85 {
        mem_sec.extend([1, 1]);
        uleb(&mut mem_sec, pages);
        uleb(&mut mem_sec, pages);
        memories = 1;
    } else if memory < 88 {
        mem_sec.extend([1, 0]);
        uleb(&mut mem_sec, pages);
        memories = 1;
    } else if memory < 91 {
        mem_sec.extend([1, 1]);
        uleb(&mut mem_sec, pages);
        uleb(&mut mem_sec, pages + 1);
        memories = 1;
    } else if memory < 93 {
        mem_sec.extend([1, 3]);
        uleb(&mut mem_sec, pages);
        uleb(&mut mem_sec, pages);
        memories = 1;
    } else if memory < 95 {
        mem_sec.extend([1, 5]);
        uleb(&mut mem_sec, pages);
        uleb(&mut mem_sec, pages);
        memories = 1;
    } else if memory < 97 {
        mem_sec.extend([2, 1]);
        uleb(&mut mem_sec, pages);
        uleb(&mut mem_sec, pages);
        mem_sec.extend([1, 1, 1]);
        memories = 2;
    } else if memory < 98 {
        mem_sec.push(0);
    }
    let passed_pages = if r.chance(5) { pages + 1 } else { pages };

    // Globals with the heap among them.
    let mut globals: Vec<Global> = Vec::new();
    let mut global_sec = Vec::new();
    let before = r.below(4);
    let after = r.below(3);
    let mut heap_index = 0;
    let mut entries = 0u64;
    let mut body = Vec::new();
    for i in 0..before + 1 + after {
        let (ty, mutable) = if i == before {
            heap_index = globals.len();
            match r.below(40) {
                0 => (vec![0x7f], true),
                1 => (vec![0x7e], false),
                2 => (vec![0x6c], false),
                _ => (vec![0x7f], false),
            }
        } else {
            let ty = valtype(r, types.len());
            (ty, r.chance(15))
        };
        body.extend(&ty);
        body.push(mutable as u8);
        if i == before && ty == [0x7f] && r.chance(85) {
            body.push(0x41);
            let v = match r.below(8) {
                0 => *r.pick(&[0i64, 4, 8, 9, 12, -8, -2147483648, 2147483640]),
                1 => (pages * 65536) as i64 - 120 + 8 * (r.below(3) as i64 - 1),
                2 => (pages * 65536) as i64 - 4 + 8 * (r.below(3) as i64 - 1),
                _ => (r.below(pages * 65536 / 8 + 4) * 8) as i64,
            };
            if r.chance(5) {
                sleb_padded(&mut body, v as i32);
            } else {
                sleb(&mut body, v as i32 as i64);
            }
            body.push(0x0b);
        } else {
            global_init(r, &mut body, &ty, &globals, funcs);
        }
        globals.push(Global { ty, mutable });
        entries += 1;
    }
    uleb(&mut global_sec, entries);
    global_sec.extend(body);

    // Exports.
    let mut exports: Vec<(Vec<u8>, u8, u64)> = Vec::new();
    let mut add = |r: &mut Rng, n: &[u8], kind: u8, index: u64, percent: u64| {
        if r.chance(percent) {
            exports.push((n.to_vec(), kind, index));
        }
    };
    if memories > 0 {
        let index = if memories == 2 && r.chance(30) { 1 } else { 0 };
        add(r, b"memory", 2, index, 96);
    }
    let heap_kind = if r.chance(3) { 0 } else { 3 };
    let heap_target = if heap_kind == 0 {
        0
    } else if r.chance(5) {
        r.below(globals.len() as u64)
    } else {
        heap_index as u64
    };
    add(r, b"__heap_base", heap_kind, heap_target, 96);
    let layout_target = if r.chance(5) { index_of[1] } else { index_of[0] } as u64;
    let kind = if r.chance(2) { 3 } else { 0 };
    let index = if r.chance(2) { 0 } else { layout_target };
    add(r, b"draw_layout", kind, index, 97);
    let out_name: &[u8] = if pixels { b"draw_rgba" } else { b"draw_run" };
    let out_kind = if r.chance(3) { 3 } else { 0 };
    add(r, out_name, out_kind, if out_kind == 3 { 0 } else { index_of[1] as u64 }, 96);
    if both {
        let other: &[u8] = if pixels { b"draw_run" } else { b"draw_rgba" };
        add(r, other, 0, index_of[2] as u64, 100);
    }
    for k in 0..r.below(3) {
        let n = format!("x{k}");
        let index = r.below(funcs as u64);
        add(r, n.as_bytes(), 0, index, 100);
    }
    for i in (1..exports.len()).rev() {
        exports.swap(i, r.below(i as u64 + 1) as usize);
    }
    let mut export_sec = Vec::new();
    uleb(&mut export_sec, exports.len() as u64);
    for (n, kind, index) in &exports {
        name(&mut export_sec, n);
        export_sec.push(*kind);
        uleb(&mut export_sec, *index);
    }

    // Function and code sections.
    let mut func_sec = Vec::new();
    uleb(&mut func_sec, funcs as u64);
    let mut code_sec = Vec::new();
    uleb(&mut code_sec, funcs as u64);
    for &logical in &fn_order {
        let t = fn_types[logical];
        uleb(&mut func_sec, shift(t) as u64);
        let mut f = Vec::new();
        let groups = r.below(3);
        uleb(&mut f, groups);
        for _ in 0..groups {
            uleb(&mut f, 1 + r.below(3));
            let ty = valtype(r, types.len());
            // Locals must be defaultable: numeric or nullable references.
            f.extend(ty);
        }
        let results = &type_of(t).results;
        if logical == 0 && results.len() == 1 && results[0] == [0x7f] {
            f.push(0x41);
            let v = if r.chance(4) { id ^ 1 } else { id } as i32;
            if r.chance(10) {
                sleb_padded(&mut f, v);
            } else {
                sleb(&mut f, v as i64);
            }
            match r.below(30) {
                0 => f.push(0x01),
                1 => f.extend([0x41, 0, 0x1a]),
                _ => {}
            }
        } else {
            for res in results {
                default_value(&mut f, res);
            }
        }
        f.push(0x0b);
        uleb(&mut code_sec, f.len() as u64);
        code_sec.extend(f);
    }

    // Data segments.
    let mut data_sec = Vec::new();
    let segments = r.below(4);
    let mut data_count = 0;
    let mut data_body = Vec::new();
    for _ in 0..segments {
        let kind = if memories == 0 { 1 } else { *r.pick(&[0u64, 0, 0, 1, 2]) };
        uleb(&mut data_body, kind);
        if kind == 2 {
            data_body.push(0);
        }
        if kind != 1 {
            i32_expr(r, &mut data_body, &globals, 2);
            data_body.push(0x0b);
        }
        let len = r.below(20);
        uleb(&mut data_body, len);
        for _ in 0..len {
            data_body.push(r.next() as u8);
        }
        data_count += 1;
    }
    uleb(&mut data_sec, data_count);
    data_sec.extend(data_body);

    // Assemble in section order with custom sections between them.
    let mut sections: Vec<(u8, Vec<u8>)> = Vec::new();
    sections.push((1, type_sec));
    if r.chance(2) {
        let mut imp = Vec::new();
        uleb(&mut imp, 1);
        name(&mut imp, b"env");
        name(&mut imp, b"f");
        if r.chance(50) {
            imp.push(0);
            uleb(&mut imp, shift(void) as u64);
        } else {
            imp.extend([2, 1]);
            uleb(&mut imp, pages);
            uleb(&mut imp, pages);
        }
        sections.push((2, imp));
    }
    sections.push((3, func_sec));
    let table = r.chance(8);
    if table {
        sections.push((4, vec![1, 0x70, 0, 1]));
    }
    if memory < 98 {
        sections.push((5, mem_sec));
    }
    if r.chance(5) {
        let mut tag = vec![1, 0];
        uleb(&mut tag, shift(void) as u64);
        sections.push((13, tag));
    }
    sections.push((6, global_sec));
    sections.push((7, export_sec));
    if r.chance(3) {
        let starts: Vec<usize> = (0..fn_types.len()).filter(|&l| fn_types[l] == void).collect();
        if let Some(&l) = starts.first() {
            let mut s = Vec::new();
            uleb(&mut s, index_of[l] as u64);
            sections.push((8, s));
        }
    }
    if table {
        let mut elem = vec![1, 0, 0x41, 0, 0x0b, 1];
        uleb(&mut elem, r.below(funcs as u64));
        sections.push((9, elem));
    }
    if data_count > 0 && r.chance(30) {
        let mut dc = Vec::new();
        uleb(&mut dc, data_count);
        sections.push((12, dc));
    }
    sections.push((10, code_sec));
    if data_count > 0 || r.chance(20) {
        sections.push((11, data_sec));
    }
    let mut customs: Vec<(usize, Vec<u8>)> = Vec::new();
    let copies = match r.below(40) {
        0 => 0,
        1 => 2,
        _ => 1,
    };
    for _ in 0..copies {
        let mut c = Vec::new();
        name(&mut c, b"exact.drawer.layout");
        c.extend_from_slice(sig);
        customs.push((r.below(sections.len() as u64 + 1) as usize, c));
    }
    for _ in 0..r.below(3) {
        let mut c = Vec::new();
        let n: &[u8] = r.pick(&[&b"x"[..], b"exact.drawer.layou", b"exact.drawer.layoutx", b""]);
        name(&mut c, n);
        for _ in 0..r.below(6) {
            c.push(r.next() as u8);
        }
        customs.push((r.below(sections.len() as u64 + 1) as usize, c));
    }
    let mut out = b"\0asm\x01\0\0\0".to_vec();
    for i in 0..=sections.len() {
        for (at, c) in &customs {
            if *at == i {
                section(&mut out, 0, c);
            }
        }
        if let Some((id, body)) = sections.get(i) {
            section(&mut out, *id, body);
        }
    }
    (out, passed_pages)
}

pub fn run<F>(sig: &[u8], id: u32, inputs: u64, mut compare: F) -> Counts
where
    F: FnMut(&[u8], u64) -> (bool, String, String),
{
    let mut r = Rng(0x5d3a_77c1_9e2b_0f41);
    let mut counts = Counts {
        generated: 0,
        skipped: 0,
        accepted: 0,
        refused: 0,
        different: 0,
        first: None,
    };
    while counts.accepted + counts.refused + counts.different < inputs {
        let (bytes, pages) = module(&mut r, sig, id);
        counts.generated += 1;
        if wasmparser::Validator::new().validate_all(&bytes).is_err() {
            counts.skipped += 1;
            continue;
        }
        let (accepted, rust, k) = compare(&bytes, pages);
        if rust != k {
            counts.different += 1;
            if counts.first.is_none() {
                counts.first = Some((bytes, pages, rust, k));
            }
        } else if accepted {
            counts.accepted += 1;
        } else {
            counts.refused += 1;
        }
    }
    counts
}
