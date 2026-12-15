// Feed the ABI canonical Value loans, including captures that are
// nonfinite and cannot come through the persisted plan decoder.
use exact_core_eval::{check_value, ValueError};
use exact_plan::{Plan, Value};
include!("params.rs");
include!("abi/session.rs");

struct Seed(u64);

impl Seed {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn number(&mut self) -> Value {
        let n = self.next();
        Value::Number(match n % 17 {
            0 => -0.,
            1 => f64::INFINITY,
            2 => f64::NEG_INFINITY,
            3 => f64::NAN,
            _ => f64::from_bits(n),
        })
    }

    fn text(&mut self) -> Value {
        let parts = ["", "a", "\0", "\n\r", "🗺", "💡", "e\u{301}", "\u{7f}", "é"];
        let mut s = String::new();
        for _ in 0..self.next()%9 {
            s.push_str(parts[self.next() as usize % parts.len()]);
        }
        Value::str(&s)
    }

    fn value(&mut self, depth: u8) -> Value {
        match self.next() % if depth == 0 { 5 } else { 8 } {
            0 => self.number(),
            1 => Value::Bool(self.next() & 1 == 1),
            2 => self.text(),
            3 => Value::Unit,
            4 => Value::NONE,
            5 => Value::some(self.value(depth-1)),
            tag => {
                let v = (0..self.next()%4).map(|_| self.value(depth-1)).collect();
                if tag == 6 { Value::list(v) } else { Value::record(v) }
            }
        }
    }

    fn argument(&mut self, kind: usize) -> Value {
        if self.next() % 3 == 0 { return self.value(6); }
        match kind {
            0 => self.number(),
            1 => Value::list((0..self.next()%7).map(|_| {
                let score = match self.next()%5 {
                    0 => Value::NONE,
                    1 => self.value(3),
                    _ => Value::some(self.number()),
                };
                Value::record(vec![Value::Bool(self.next() & 1 != 0), score, self.text()])
            }).collect()),
            2 => self.text(),
            _ => Value::Bool(self.next() & 1 != 0),
        }
    }
}

include!("command_generate.rs");

fn main() {
    differential_emits();
    differential_commands();
    differential_pool();
    differential_prefix();
    differential_active();
    differential_values();
    differential_region();
    differential_agenda();
    differential_effects();
    differential_answers();
    differential_urls();
    differential_writes();
    differential_forward();
    differential_parent();
    differential_other();
    differential_pages();
    differential_dimensions();
    differential_boot_order();
    differential_viewports();
    let source = include_str!("parameters.rs").split_once("let source = r#\"").unwrap().1
        .split_once("\"#;").unwrap().0;
    let plan: Plan = contract::compile(source).unwrap();
    let schema = ParamSchema::new(&plan);
    let max = exact_plan::strings::MAX_STRING;
    let ty = plan.param(plan.actions[2].params.iter().next().unwrap()).ty;
    for (size, capture) in [(max-1, false), (max, false), (max+1, false), (max+1, true)] {
        let v = Value::str(&"x".repeat(size));
        let want = match check_value(&plan, ty, &v, capture) {
            Ok(()) => 0,
            Err(ValueError::StringTooLong) => 3,
            _ => panic!("unexpected string error at {size}"),
        };
        let name: &[u8] = if capture { b"@text" } else { b"text" };
        let status = ffi::cp_session_param(name, ty.0, &schema.rows, &schema.fields,
            &schema.names, &mut v.to_bytes(), &mut [0; 3]).unwrap();
        assert_eq!(status, want, "string length {size} capture {capture}");
    }
    let mut rng = Seed(0xa6c017aa7018);
    let mut counts = [0usize; 4];
    let mut candidates = [0; 3];
    let mut inspected = 0u64;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        let kind = (rng.next() % 4) as usize;
        let ty = plan.param(plan.actions[kind].params.iter().next().unwrap()).ty;
        let capture = rng.next() & 1 != 0;
        let name: &[u8] = if capture { b"@field" } else { b"field" };
        let value = rng.argument(kind);
        let mut raw = value.to_bytes();
        let wanted = match check_value(&plan, ty, &value, capture) {
            Ok(()) => 0,
            Err(ValueError::Type) => 1,
            Err(ValueError::NonFinite) => 2,
            Err(ValueError::StringTooLong) => 3,
        };
        let check = |v: &mut [u8]| ffi::cp_session_param(
            name, ty.0, &schema.rows, &schema.fields, &schema.names, v, &mut [0; 96],
        ).unwrap();
        let got = check(&mut raw);
        assert_eq!(got, wanted, "case {i} kind {kind} capture {capture} bytes {:?}", value.to_bytes());
        counts[got as usize] += 1;
        let row = plan.type_(ty);
        let mut visited = 0;
        if let (exact_plan::TypeKind::List, Value::List(items), Some(elem)) = (row.kind, &value, row.elem) {
            if plan.list_length_violation(ty, items.len()).is_none() {
                for item in items.iter() {
                    visited += 1;
                    if !item.conforms(&plan, elem) { break; }
                }
            }
        }
        let write = match check_value(&plan, ty, &value, false) {
            Ok(()) => 0,
            Err(ValueError::Type) => 1,
            Err(ValueError::NonFinite) => 2,
            Err(ValueError::StringTooLong) => 3,
        };
        let derive = if value.conforms(&plan, ty) { 0 } else if value.typed(&plan, ty) { 2 } else { 1 };
        let reply = if value.conforms(&plan, ty) { 0 } else { 4 };
        for (index, want) in [write, derive, reply].into_iter().enumerate() {
            let mut frames = [0; 96];
            let got = ffi::cp_session_candidate(index as u32 + 1, ty.0, &schema.rows, &schema.fields,
                &schema.names, &mut value.to_bytes(), &mut frames).unwrap();
            assert_eq!(got, want, "candidate {i} use {index} type {ty:?} value {value:?}");
            if index == 2 {
                assert_eq!(frames[0], visited, "reply {i} type {ty:?} value {value:?}");
                inspected += u64::from(visited);
            }
            candidates[index] += 1;
        }
        if i % 16 == 0 {
            let mut bad = value.to_bytes();
            match (i / 16) % 4 {
                0 => bad.clear(),
                1 => { bad.pop(); },
                2 => bad.extend([((i / 64) & 255) as u8]),
                _ => bad = vec![2, 1, 0, 0, 0, 0x80 | (rng.next() as u8)],
            }
            assert!(Value::from_bytes(&bad).is_err());
            let mut copy = bad.clone();
            assert_eq!(check(&mut copy), 1, "invalid case {i} bytes {bad:?}");
            invalid += 1;
        }
    }
    let (callbacks, combined) = demand_batches(&mut Seed(0xda7a55c014f1));
    println!("{callbacks} {combined}");
    let (batches, routed) = fold_cases(&mut Seed(0xda7a55c014f0));
    println!("{batches} {routed}");
    println!("{} {} {} {inspected}", candidates[0], candidates[1], candidates[2]);
    let (selected, skipped, literals, expressions) = canvas_cases(&mut rng);
    let (reads, ignored) = window_cases(&mut rng);
    let (refresh, keep) = terminal_cases(&mut rng);
    println!("{refresh} {keep}");
    println!("{reads} {ignored}");
    println!("{selected} {skipped} {literals} {expressions}");
    println!("{} {} {} {} {}", counts.iter().sum::<usize>(), counts[0], counts[1], counts[2], invalid);
}

#[allow(dead_code)]
mod original {
    include!("scan.rs");
}

fn canvas_cases(rng: &mut Seed) -> (usize, usize, usize, usize) {
    use original::{Scan, Value as Lit};
    let mut session = host::Session::new(1).unwrap();
    session.create(0).unwrap();
    let mut launch = [0; 10];
    launch[1..4].copy_from_slice(&[1, 1, u32::MAX as u64]);
    assert_eq!(session.send(0, 0, &[], &[], &mut launch).unwrap(), 0);
    let mut selected = 0;
    let mut skipped = 0;
    let mut literals = 0;
    let mut expressions = 0;
    for case in 0..1_000_000 {
        let query = rng.text();
        let name = query.text();
        let mut drawers = std::collections::BTreeSet::new();
        for _ in 0..rng.next()%5 {
            drawers.insert(rng.text().text().to_owned());
        }
        let bits = rng.next();
        if bits & 1 == 0 { drawers.insert(name.to_owned()); }
        let mut text = name.as_bytes().to_vec();
        let ends = drawers.iter().map(|d| {
            text.extend(d.as_bytes());
            text.len() as u64
        }).collect::<Vec<_>>();
        let node = if bits & 2 == 0 { 10 } else { (bits >> 8) & 255 };
        let present = (bits >> 2) & 1;
        let count = (bits >> 3) & 7;
        let state = (bits >> 6) & 1;
        let mut msg = [0; 10];
        msg[..5].copy_from_slice(&[name.len() as u64, node, present, count, state]);
        let wanted = if node != 10 || present == 0 || !drawers.contains(name) { 0 }
            else if count == 0 { 3 } else { state+1 };
        let status = session.send(0, 71, &text, &ends, &mut msg).unwrap();
        assert_eq!((status, msg[0]), (0, wanted), "drawer {case} {name:?} {drawers:?} bits {bits}");
        if wanted == 0 { skipped += 1; } else { selected += 1; }

        let mut code = Vec::new();
        match rng.next()%4 {
            0 => { code.push(0); code.extend(rng.next().to_le_bytes()); }
            1 => code.extend([1, (rng.next() & 1) as u8]),
            2 => { code.push(2); code.extend((rng.next() as u32).to_le_bytes()); }
            _ => {
                code.push(0);
                code.extend(rng.next().to_le_bytes());
                code.push(0);
                code.extend(rng.next().to_le_bytes());
                code.push(exact_plan::Opcode::Add as u8);
            }
        }
        code.push(40);
        let want = match Scan::default().literal(&code) {
            Ok(Lit::Number(n)) => Some((1, n.to_bits())),
            Ok(Lit::Bool(v)) => Some((0, v as u64)),
            Ok(Lit::Str(id)) => Some((2, id.0 as u64)),
            Err(_) => None,
        };
        let mut dst = [0; 3];
        let status = ffi::cp_literal(&code, &mut dst).unwrap();
        assert_eq!((status == 0).then_some((dst[1], dst[2])), want, "literal {case} {code:?}");
        if want.is_some() { literals += 1; } else { expressions += 1; }
    }
    (selected, skipped, literals, expressions)
}

include!("window.rs");

fn window_cases(rng: &mut Seed) -> (usize, usize) {
    use exact_plan::page::Page;
    let mut session = host::Session::new(1).unwrap();
    session.create(0).unwrap();
    let mut msg = [0; 10];
    msg[1..4].copy_from_slice(&[1, 1, u32::MAX as u64]);
    assert_eq!(session.send(0, 0, &[], &[], &mut msg).unwrap(), 0);
    let mut reads = 0;
    let mut ignored = 0;
    for fields in [
        "hasFocus: bool", "visibilityState: string", "persisted: bool", "restores: number",
        "onLine: bool", "hasFocus: bool, restores: number", "persisted: bool, onLine: bool",
        "hasFocus: bool, visibilityState: string, restores: number, persisted: bool",
    ] {
        let source = format!("type Page = {{ {fields} }}\ncomponent App:\n  resource page = exactPage() as shape Page\n  view:\n    text \"window\"\n");
        let p = contract::compile(&source).unwrap();
        let (text, ends) = window_schema(&p, &[0]);
        for i in 0..125_000 {
            let from = rng.next() as u32;
            let to = match i%4 {
                0 => from,
                1 => from ^ (1 << (rng.next()%32)),
                2 => from ^ (rng.next() as u16 as u32),
                _ => rng.next() as u32,
            };
            let old = Page::from_bits(from);
            let next = Page::from_bits(to);
            let want = exact_core_data::host_facts::reads_window(&p, &p.resources[0], Some((old, next)));
            msg.fill(0);
            msg[0] = old.bits().into();
            msg[1] = next.bits().into();
            let status = session.send(0, 73, &text, &ends, &mut msg).unwrap();
            assert_eq!((status, msg[0], msg[1], msg[2]), (0, 0, want as u64, 0),
                "window fields {fields} old {from} next {to}");
            if want { reads += 1; } else { ignored += 1; }
        }
    }
    (reads, ignored)
}

fn terminal_cases(rng: &mut Seed) -> (usize, usize) {
    use exact_plan::{RUNNER_OWNED_SOURCES, runner_owned_source};
    let mut session = host::Session::new(1).unwrap();
    session.create(0).unwrap();
    let mut msg = [0; 10];
    msg[1..4].copy_from_slice(&[1, 1, u32::MAX as u64]);
    assert_eq!(session.send(0, 0, &[], &[], &mut msg).unwrap(), 0);
    let mut refresh = 0;
    let mut ignored = 0;
    for i in 0..1_000_000 {
        let flags = rng.next();
        let other = rng.text();
        let name = match flags % 4 {
            0 => RUNNER_OWNED_SOURCES[i % RUNNER_OWNED_SOURCES.len()],
            1 => "exactAccount",
            2 => "exactpage",
            _ => other.text(),
        };
        let data = flags & 8 == 0;
        let mut sources = Vec::new();
        if flags & 16 == 0 { sources.push(other.text()); }
        if flags & 32 == 0 { sources.push(name); }
        if flags & 64 == 0 { sources.push("exactPage"); }
        let mut text = name.as_bytes().to_vec();
        let ends = sources.iter().map(|s| {
            text.extend(s.as_bytes());
            text.len() as u64
        }).collect::<Vec<_>>();
        let want = data && !runner_owned_source(name) && (sources.is_empty() || sources.contains(&name));
        msg[..2].copy_from_slice(&[name.len() as u64, data as u64]);
        let status = session.send(0, 74, &text, &ends, &mut msg).unwrap();
        assert_eq!((status, msg[0]), (0, want as u64), "terminal {i} {name:?} {sources:?} data {data}");
        if want { refresh += 1; } else { ignored += 1; }
    }
    (refresh, ignored)
}

fn fold_cases(rng: &mut Seed) -> (usize, usize) {
    use std::collections::BTreeMap;
    let mut routed = 0;
    let mut batches = 0;
    for n in (0..1_000_000).map(|i| i % 16).chain([49, 256, 4097, 10000]) {
        let ids = (0..n).map(|_| {
            let v = rng.next();
            match v & 3 {
                0 => u32::MAX,
                1 => v as u32,
                _ => (v >> 2) as u32 % 8,
            }
        }).collect::<Vec<_>>();
        let key = if n == 0 || rng.next() & 1 == 0 { rng.next() % 9 }
            else { ids[rng.next() as usize % n] as u64 + 1 };
        let mut last = BTreeMap::new();
        for (i, &id) in ids.iter().enumerate() { last.insert(id, i as u32); }
        let pos = last.keys().position(|&id| id as u64 + 1 == key).map_or(0, |p| p as u64 + 1);
        let mut order = vec![u32::MAX; n];
        let got = ffi::cp_session_fold(&ids, key, &mut order).unwrap();
        assert_eq!(got, (pos << 32) | last.len() as u64, "batch {batches}");
        assert!(last.values().eq(order[..last.len()].iter()), "batch {batches}");
        routed += (pos != 0) as usize;
        batches += 1;
    }
    (batches, routed)
}

include!("access.rs");

fn demand_batches(rng: &mut Seed) -> (usize,usize) {
    use exact_core_eval::Demand::{self, *};
    use std::collections::BTreeMap;
    let table = [Observe, More, Retry, MoreOrRetry, Refresh];
    let mut keys = Vec::new();
    let mut tags = Vec::new();
    let mut count = 0;
    let mut merged = 0;
    for i in 0..1_000_000 {
        let n = i % 16;
        let mut wanted = BTreeMap::<u32,Demand>::new();
        keys.clear();
        tags.clear();
        for _ in 0..n {
            let resource = match rng.next() % 9 { 8 => u32::MAX, x => x as u32 };
            let tag = rng.next() as usize % 5;
            keys.push(resource);
            tags.push(tag as u8);
            let d = table[tag];
            wanted.entry(resource).and_modify(|v| *v = v.merge(d)).or_insert(d);
        }
        let mut order = [0;16];
        let mut answers = [0;16];
        let size = ffi::cp_session_demands(&keys, &tags, &mut order, &mut answers).unwrap();
        assert_eq!(size as usize, wanted.len(), "length at case {i}");
        merged += n - wanted.len();
        for ((key, demand), answer) in wanted.into_iter().zip(answers) {
            assert_eq!(key, (answer>>32) as u32, "key at case {i}");
            assert_eq!(demand, table[answer as u32 as usize], "value at case {i}");
        }
        let declared = keys.iter().copied().map(u64::from).collect::<Vec<_>>();
        let kind = (rng.next()%4) as u32;
        let flags = rng.next() % 32;
        let expected = access::run(kind as u64, flags, &declared);
        let got = ffi::cp_session_access(kind, flags&1!=0, flags&2!=0, flags&4!=0, flags&8!=0,
                                         flags&16!=0, 2, &declared).unwrap();
        assert_eq!(u64::from(got), expected, "callback {i}");
        count+=1;
    }
    (count,merged)
}

mod projection {include!("viewport.rs.projection");}
mod viewport_cases {include!("viewport_cases.rs");}

fn differential_viewports() {
    use projection::{words,decode,env_words};
    let mut rng = Seed(0xda7a55c014f2);
    let mut changed = 0u32;
    let mut retained = 0u32;
    for i in 0..1_000_000 {
        let flags = rng.next() as u32;
        let width = rng.next() as i32;
        let height = rng.next() as i32;
        let ios = flags&4 != 0;
        let body = f32::from_bits(rng.next() as u32);
        let (inputs,_,mut reference,points,pixels) = viewport_cases::sample(flags,width,height,ios,body);
        let [a,b,c,d]=inputs.insets;
        let host=inputs.viewport_points.map(|p|p.map(f32::to_bits));
        let env=inputs.layout_env.as_ref().map(env_words);
        let mut dst=[u32::MAX;36];
        assert!(ffi::cp_session_viewport(&[width,height,a,b,c,d],host.as_ref().map_or(&[],|p|&p[..]),
            env.as_ref().map_or(&[],|e|&e[..]),flags,body.to_bits(),ios,&mut dst).unwrap());
        assert_eq!(ffi::cp_session_split_pixels(width).unwrap(),pixels);
        assert_eq!(&dst[34..],&points.map(f32::to_bits));
        assert_eq!(&dst[..34],&words(&reference));
        assert_eq!(words(&decode(&dst)),words(&reference));
        let mut proposed = reference;
        match i%7 {
            0 => proposed.points[1] = f32::from_bits(rng.next() as u32),
            1 => proposed.preferences ^= flags,
            2 => proposed.fold.separating ^= true,
            3 => proposed.fold.segments[i%4].x = f32::from_bits(rng.next() as u32),
            4 => proposed.ios_accessibility_text_size = Some(true),
            5 => proposed.safe_area[i%4] = -0.,
            _ => (),
        }
        let host = if i%2==0 { body } else { f32::from_bits(rng.next() as u32) };
        let mut current = words(&reference);
        let mut old = [0xabbadaba;34];
        let saved=reference.resize(proposed,host);
        let n=if i%7==0 {2} else {34};
        let code=ffi::cp_session_resize(host.to_bits(), &words(&proposed)[..n], &mut current, &mut old).unwrap();
        assert_eq!(code, saved.is_some() as u32);
        assert_eq!(current,words(&reference));
        assert_eq!(old,saved.as_ref().map(words).unwrap_or([0xabbadaba;34]));
        if saved.is_some() { changed+=1; } else { retained+=1; }
    }
    println!("{changed} {retained}");
}

include!("post_reference.rs");

fn differential_boot_order() {
    use std::collections::BTreeSet;
    let mut rng = Seed(0xda7a55c014f3);
    let mut pool = Vec::<u8>::new();
    let mut held=0usize;
    let mut mixed=0usize;
    let mut guards=BTreeSet::<usize>::new();
    let mut waits=BTreeSet::<usize>::new();
    let mut selected=Vec::new();
    let mut before=Vec::new();
    let mut after=Vec::new();
    for case in 0..1_000_000 {
        pool.clear();
        waits.clear();
        guards.clear();
        before.clear();
        after.clear();
        selected.clear();
        for k in 0..4 {
            if rng.next() & 1 != 0 { guards.insert(k); selected.push(k as u32); }
        }
        let router=(rng.next()&1==0).then_some(0u32);
        let hold=(rng.next()&1==0).then_some(1u32);
        let mut spans=[0u64;4];
        for (d,span) in spans.iter_mut().enumerate() {
            let at=pool.len();
            for j in 0..(rng.next()%6) {
                let op=if j==0 && d==0 {case as u8} else {
                    [6,7,8,43,45,50,53,56,57,58,59,60,4,0,40,255][rng.next() as usize%16]
                };
                pool.push(op);
                if matches!(op,4|40) { continue; }
                let arg=match rng.next()%12 {
                    0=>u32::MAX,
                    1=>rng.next() as u32,
                    _=>rng.next() as u32%4,
                };
                pool.extend(arg.to_le_bytes());
                if op==0 {pool.extend(arg.to_le_bytes());}
            }
            if pool.len()>at && rng.next()%5==0 { pool.truncate(pool.len()-1); }
            *span=((at as u64)<<32)|((pool.len()-at) as u64);
        }
        let mut order=[4u64,0,1,6,2,7,3,5];
        for &id in &order {
            let i=id as usize;
            let wait=if i>=4 { !guards.contains(&(i-4)) } else {
                let at=(spans[i]>>32) as usize;
                let end=at+spans[i] as u32 as usize;
                let value=after_guard(&pool[at..end],router,hold,&guards,&waits);
                if value { waits.insert(i); }
                value
            };
            if wait { after.push(id); } else { before.push(id); }
        }
        let cut=before.len();
        if cut!=0 && !after.is_empty() { mixed+=1; }
        held+=after.len();
        before.extend_from_slice(&after);
        let flag=|n:Option<u32>| n.map_or(u64::MAX,u64::from);
        let got=ffi::cp_session_boot_order(true,flag(router),flag(hold),&pool,&spans,&selected,
            &mut order,&mut [u64::MAX;12]).unwrap();
        assert_eq!((got,order.as_slice()),(cut as u64,before.as_slice()),
            "case {case} {router:?} {hold:?} {selected:?} {spans:?} {pool:?}");
    }
    println!("1000000 {mixed} {held}");
}

fn differential_dimensions() {
    use exact_core::layout_seam::Constraints;
    let mut rng=Seed(0xda7a55c014f4);
    let mut rejected=0;
    for i in 0..1_000_000 {
        let mut length=|| match rng.next()%4 {
            0 => (rng.next() as u32 & 0x7fffffff) as f32/64.,
            1 => ((rng.next() as u32 & 32767) as f32 + 0.5)/64.,
            2 => f32::from_bits(0x4c000000 + (rng.next()%7) as u32 - 3),
            _ => f32::from_bits(rng.next() as u32),
        };
        let w=length();
        let h=length();
        let mut msg=[1,1,1,w.to_bits() as u64,h.to_bits() as u64,1,0];
        let result=ffi::cp_session_bounds(true,&mut msg).unwrap();
        match Constraints::from_points(w,h) {
            Some(c) => assert_eq!((result,msg[0],msg[1]),(0,1,(c.width as u64)<<32 | c.height as u64),
                "case {i} {w:?} {h:?}"),
            None => {
                rejected+=1;
                assert_eq!((result,msg[0]),(5,0),"case {i} {w:?} {h:?}");
            }
        }
    }
    println!("1000000 {rejected}");
}

mod native {
    pub use super::ffi;
}

include!("number_pages.rs");

fn differential_pages() {
    let source = r#"component App:
  state visible = false
  action count(cpCount: number[]):
    visible = true
  action flags(cpFlags: bool[]):
    visible = false
  action word(cpWord: string):
    visible = true
  view:
    text "ok"
"#;
    let plan = contract::compile(source).unwrap();
    let schema = ParamSchema::new(&plan);
    let mut rng = Seed(0xda7a55c014f5);
    let mut overflow = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        let n = if i % 128 == 0 { 255 + (rng.next()%261) as usize } else { (rng.next()%17) as usize };
        let row = if i % 13 == 0 { 1 } else if i % 11 == 0 { 2 } else { 0 };
        let ty = plan.param(plan.actions[row].params.iter().next().unwrap()).ty;
        let mode = (rng.next()%4) as u32;
        let capture = mode == 0 && rng.next()%2 == 0;
        let name: &[u8] = if capture { b"@field" } else { b"field" };
        let at = (rng.next()%(n as u64 + 1)) as usize;
        let mut items: Vec<_> = (0..n).map(|j| if at == j { rng.number() } else {
            Value::Number(f64::from_bits(rng.next()))
        }).collect();
        if n>256 { overflow+=1; }
        if n>256 && i%512 == 0 {
            items[0] = Value::Number(f64::NAN);
            items[256] = Value::Bool(false);
            let mixed = Value::list(items);
            let result = number_pages(&schema, mode, name, ty.0, &mixed);
            let want = if mode == 3 { 4 } else { 1 };
            assert!(matches!(check_value(&plan,ty,&mixed,capture), Err(ValueError::Type)));
            if row == 2 {
                // A scalar type rejects the list before inspecting any element.
                assert_eq!(result, Some((want,0)), "non-list type at {i}");
            } else {
                assert_eq!(result, None, "mixed list at {i}");
                let mut raw = mixed.to_bytes();
                let mut stack = [0; 96];
                let got = if mode == 0 {
                    ffi::cp_session_param(name,ty.0,&schema.rows,&schema.fields,&schema.names,&mut raw,&mut stack).unwrap()
                } else {
                    ffi::cp_session_candidate(mode,ty.0,&schema.rows,&schema.fields,&schema.names,&mut raw,&mut stack).unwrap()
                };
                assert_eq!(got,want,"canonical list path at {i}");
                if mode == 3 { assert_eq!(stack[0],1,"first item at {i}"); }
            }
            invalid+=1;
            continue;
        }
        let visits = if row == 0 {
            let elem = plan.type_(ty).elem.unwrap();
            items.iter().position(|v| !v.conforms(&plan,elem)).map_or(n, |i| i+1)
        } else if row == 1 { n.min(1) } else { 0 };
        let value = Value::list(items);
        let expected = match check_value(&plan,ty,&value,capture) {
            Ok(()) => 0,
            Err(_) if mode == 3 => 4,
            Err(ValueError::Type) => 1,
            Err(ValueError::NonFinite) => 2,
            Err(ValueError::StringTooLong) => unreachable!(),
        };
        let (got, checked) = number_pages(&schema,mode,name,ty.0,&value).unwrap();
        assert_eq!(got,expected,"page {i} {n} mode {mode} row {row}");
        if mode==3 { assert_eq!(checked as usize,visits,"visits {i} {n} row {row}"); }
    }
    println!("1000000 {overflow} {invalid}");
}

fn differential_other() {
    let mut rng = Seed(0xda7a55c014f6);
    let mut same = 0;
    for i in 0..1_000_000 {
        let a = rng.value(5);
        let b = if rng.next()%2 == 0 { a.clone() } else { rng.value(5) };
        let got = ffi::cp_session_other(&mut a.to_bytes(), &mut b.to_bytes()).unwrap();
        assert_eq!(got, (a != b) as u32, "aggregate pair {i} {a:?} {b:?}");
        if got == 0 { same += 1; }
    }
    println!("1000000 {same}");
}

fn differential_parent() {
    use exact_core_plan::WINDOWS;
    use exact_schema::{NodeType, PropId};
    use original::{Scan, Value as Lit};
    let mut rng = Seed(0xda7a55c014f7);
    let mut enabled = 0;
    for i in 0..1_000_000 {
        let selection = rng.next() as u32;
        let list = NodeType::List as u32;
        let node = if rng.next()%2 == 0 { list } else { rng.next() as u8 as u32 };
        let mut keys = Vec::new();
        let mut pool = Vec::new();
        let mut expected = false;
        for _ in 0..rng.next()%7 {
            let key = match rng.next()%4 {
                0 => (1<<16) | PropId::Virtualized as u64,
                1 => rng.next() as u16 as u64,
                _ => PropId::Virtualized as u64,
            };
            let code: &[u8] = match rng.next()%6 {
                0 => &[1,0,40],
                1 => &[0,1,0,0,0,0,0,0,0,40],
                2 => &[1,1,1,0,40],
                3 => &[2,1,0,0,0,40],
                _ => &[1,1,40],
            };
            if selection & WINDOWS != 0 && node == list && key == PropId::Virtualized as u64
                && matches!(Scan::default().literal(code), Ok(Lit::Bool(true))) {
                expected = true;
            }
            keys.extend([key, ((pool.len() as u64)<<32) | code.len() as u64]);
            pool.extend_from_slice(code);
        }
        let answer = ffi::cp_session_parent(selection,node,&pool,&keys).unwrap();
        assert_eq!(answer, expected as u32, "parent {i} {selection} {node} {keys:?} {pool:?}");
        if expected { enabled+=1; }
    }
    println!("1000000 {enabled}");
}

include!("forward.rs");

fn differential_forward() {
    use exact_plan::{ActionsId, ActionsRange, ArgsRange, SlotsRange, ComponentDefsId,
        ComponentDefFramesRow, ComponentUseFramesRow, ComponentUseActionsRow,
        ComponentUseActionsRange, ComponentUsesId};
    let mut rng = Seed(0xda7a55c014f8);
    let mut p = Plan::default();
    let mut counts = [0; 6];
    for trial in 0..1_000_000 {
        p.component_def_frames.clear();
        p.component_use_frames.clear();
        p.component_use_actions.clear();
        for n in 0..rng.next()%6 {
            let begin = if rng.next()%4 == 0 { u32::MAX-5 } else { n as u32*4 };
            p.component_def_frames.push(ComponentDefFramesRow {
                def:ComponentDefsId(n as u32),
                slots:SlotsRange { start:rng.next() as u32, len:0 },
                action_props:ActionsRange { start:begin, len:(rng.next()%5) as u32 },
            });
        }
        for n in 0..rng.next()%6 {
            let start = p.component_use_actions.len() as u32;
            let len = (rng.next()%5) as u32;
            for _ in 0..len {
                p.component_use_actions.push(ComponentUseActionsRow {
                    target: ActionsId(rng.next() as u32),
                    curried: ArgsRange { start:rng.next() as u16 as u32, len:rng.next() as u16 as u32 }
                });
            }
            p.component_use_frames.push(ComponentUseFramesRow {
                use_id:ComponentUsesId(n as u32), slot_arm: None,
                action_args:ComponentUseActionsRange { start, len },
            });
        }
        let (bytes, defs, uses) = frame_bytes(&p);
        let id = ActionsId(if rng.next()%4 == 0 {u32::MAX-(rng.next()%7) as u32} else {(rng.next()%16) as u32});
        let depth = rng.next()%19;
        let key = match rng.next()%10 {0=>0,1=>u64::MAX,_=>1+rng.next()%5};
        let prop = p.component_action_prop(id);
        let def = if rng.next()%2 == 0 { prop.map_or(0,|(d,_)|d.0) } else { (rng.next()%5) as u32 };
        let mut msg = [defs, uses, id.0.into(), depth, key, def.into()];
        let got = ffi::cp_session_forward(&bytes,&mut msg).unwrap();
        let kind = match prop {
            None => 0,
            Some(_) if depth >= 16 => 4,
            Some(_) if key == 0 => 1,
            Some(_) if key == u64::MAX => 5,
            Some((d,_)) if d.0 != def => 2,
            Some((_,k)) => {
                let frame = p.use_frame(ComponentUsesId((key-1) as u32));
                if let Some(n) = frame.and_then(|f| f.action_args.iter().nth(k as usize)) {
                    let row = p.component_use_action(n);
                    assert_eq!(msg[2..5],[u64::from(row.target.0),row.curried.start.into(),row.curried.len.into()]);
                    3
                } else { 5 }
            }
        };
        assert_eq!(got, [0,0,0,0,3,9][kind], "frame {trial}");
        if got == 0 { assert_eq!(msg[0], kind as u64); }
        if kind == 2 || kind == 3 { assert_eq!(msg[1], depth+1); }
        counts[kind] += 1;
    }
    for n in counts { print!("{n} "); }
}

include!("written.rs");

fn differential_writes() {
    let mut rng = Seed(0xda7a55c014f9);
    let mut counts = [0; 4];
    for trial in 0..1_000_000 {
        let size = (rng.next()%20) as usize;
        let slot = (rng.next()%22) as usize;
        let (a,b) = if trial%64 == 0 {
            let mut rows = vec![Value::Number(-0.); 255 + (rng.next()%265) as usize];
            if trial%128 == 0 { rows[14]=Value::some(Value::str("prefix")); }
            let a = Value::list(rows.clone());
            *rows.last_mut().unwrap() = if trial%192 == 0 { rng.number() } else { Value::Number(0.) };
            counts[3] += 1;
            (a,Value::list(rows))
        } else {
            let a = rng.value(5);
            let b = if rng.next()%2 == 0 { a.clone() } else { rng.value(5) };
            (a,b)
        };
        let observed = written(slot,size,|| { assert!(slot<size); &a },&b);
        let expected = (slot<size).then(|| a != b);
        assert_eq!(observed, expected, "written {trial} {a:?} {b:?}");
        counts[observed.map_or(2,usize::from)] += 1;
    }
    for n in counts { print!("{n} "); }
}

mod route_projection {
    use exact_core_eval::routes as exact_route;
    include!("wire.rs");
}

fn differential_urls() {
    let source=include_str!("urls.contract");
    let plan=contract::compile(source).unwrap();
    let routes=exact_core_eval::routes::Routes::new(&plan).unwrap();
    let wire=route_projection::Wire::plan(&plan).unwrap().current(&routes.table).unwrap();
    let mut rng=Seed(0xda7a55c014fa);
    let mut arena=vec![0;8192];
    let mut accepted=0;
    let mut redirects=0;
    let mut changed=0;
    let mut windows=[0;4];
    let names=["openWindow","openWindow!","open","OPENWINDOW","openWindow\0","close",""];
    let paths=["/i/","/old/","/","/s","/p/","/f","/c","//","/?_ctx=",""];
    let parts=["","0","0001","4294967296","-1","1.5","intro","%31","%2f","%FF","%","a","?","\0","字"," "];
    let queries=["","?flag=true","?flag=0","?flag=false","?q=","?sort=Top","?sort=X","?q=1&q=2",
        "?q=ok&offset=-9","?offset=0","?q=+","?q=%2B","?","?_ctx=%2F","?q=%E5%AD%97","?bad=1"];
    for trial in 0..1_000_000 {
        let mask=rng.next();
        let name=if mask&64!=0 { names[0] } else { names[rng.next() as usize%names.len()] };
        let (routed,has,filtering,reset,guards)=(mask&1!=0,mask&2!=0,mask&4!=0,mask&8!=0,mask&16!=0);
        let expected=match (name,filtering,routed,has,reset && guards) {
            ("openWindow",true,_,_,true)=>3,
            ("openWindow",false,true,true,_)=>1,
            ("openWindow",false,true,false,_)=>2,
            _=>0,
        };
        let kind=ffi::cp_session_open(name.as_bytes(),routed,has,filtering,reset,guards).unwrap();
        assert_eq!(kind,expected,"command {trial} {name:?} {mask}");
        windows[kind as usize]+=1;
        let mut raw=match rng.next()%6 {
            0|1=>format!("/i/{}",rng.next()%10000),
            2=>format!("/old/{}",rng.next()%10000),
            _=>format!("{}{}",paths[rng.next() as usize%paths.len()],parts[rng.next() as usize%parts.len()]),
        };
        if rng.next()%3!=0 { raw.push_str(queries[rng.next() as usize%queries.len()]); }
        match rng.next()%24 {
            0=>raw.push_str("#fragment"),
            1=>raw.push_str("?q=\n"),
            2=>raw.push_str("&q=%00"),
            3=>raw.push((rng.next() as u8) as char),
            4=>raw.push_str("#"),
            5=>raw.push_str("?q=a#b#c"),
            _=>(),
        }
        if trial%65536==0 { raw="/i/7?q=".to_owned()+&"a".repeat(4095+trial%3); }
        let expected=routes.canonical_url(&raw).ok();
        let at=loop {
            let at=ffi::cp_session_url(&wire.0,raw.as_bytes(),&mut arena).unwrap();
            if at!=u32::MAX { break at as usize; }
            arena.resize(arena.len()*2,0);
        };
        let result=(at!=0).then(|| {
            let n=arena[at] as usize;
            String::from_utf8(arena[at+1..at+1+n].iter().map(|&b|u8::try_from(b).unwrap()).collect()).unwrap()
        });
        assert_eq!(result,expected,"window {trial} {raw:?}");
        if let Some(value) = result {
            accepted+=1;
            if value!=raw {changed+=1;}
            if raw.starts_with("/old/") { redirects+=1; }
        }
    }
    print!("{accepted} {changed} {redirects} ");
    for n in windows { print!("{n} "); }
}

include!("answer_pages.rs");

fn differential_answers() {
    use exact_plan::{ResourcesId,StrId};
    use exact_core_plan::{PAGINATED,WorkTarget};
    mod original_order {
        use exact_plan::Plan;
        use exact_core_plan::{PAGINATED,WorkTarget};
        include!("reply_order.rs");
        pub fn order(p: &Plan, mask:u32, input:&[(WorkTarget,u64,usize)], live:bool)->Vec<u64> {
            reference(p,mask,input,live)
        }
    }
    let mut rng=Seed(0xda7a55c014fb);
    let mut plan=contract::compile(include_str!("page.contract")).unwrap();
    let page=plan.resource_pages[0].clone();
    let mut commands=[0u64;4];
    let mut pages=0;
    for trial in 0..1_000_000 {
        let mask=rng.next() as u32;
        plan.resource_pages.clear();
        let stride=1+(rng.next()%4) as u32;
        for i in 0..rng.next()%7 {
            let mut row=page.clone();
            row.resource=ResourcesId(i as u32*stride);
            plan.resource_pages.push(row);
        }
        let mut input=Vec::new();
        let mut targets=Vec::new();
        for pos in 0..rng.next() as usize%17 {
            let id=rng.next() as usize%12;
            let (kind,target) = match rng.next()%5 {
                0=>(0,WorkTarget::Mutation{index:id,source:StrId(0),fetch:None}),
                1=>(2,WorkTarget::Member{family:id,id:pos}),
                _=>(1,WorkTarget::Resource(id)),
            };
            targets.push((kind<<32)|id as u64);
            input.push((target,0u64,pos));
        }
        let live=!input.is_empty() && rng.next()%2==0;
        let expected=original_order::order(&plan,mask,&input,live);
        let mut result=vec![u64::MAX;targets.len()];
        let n=ffi::cp_session_answers(mask,live,&page_bytes(&plan),&targets,&mut result).unwrap();
        assert_eq!(n as usize, expected.len(),"answer count {trial} {targets:?} {mask} {live}");
        assert_eq!(&result[..n as usize],expected,"answer order {trial} {targets:?} {mask} {live}");
        for call in expected { commands[(call>>32) as usize-1]+=1; }
        if mask & PAGINATED!=0 && !plan.resource_pages.is_empty() { pages+=1; }
    }
    print!("1000000 {pages} ");
    for n in commands { print!("{n} "); }
}

fn differential_effects() {
    mod gates {
        include!("effects_reference.rs");
        pub fn want(select:u32,data:bool,input:&[u64]) -> (u64,u64,u64,u64) {
            reference(select,data,input)
        }
    }
    let mut rng=Seed(0xda7a55c014fc);
    let mut totals=[0;5];
    for trial in 0..1_000_000 {
        let select=rng.next() as u32;
        let data=rng.next()&1==1;
        let mut a=[0;12];
        for v in &mut a {
            *v=match rng.next()%6 {
                0=>1,1=>u32::MAX as u64+1,2=>u64::MAX,_=>0,
            };
        }
        let want=gates::want(select,data,&a);
        let tasks=ffi::cp_session_prepare(select,data,a[0],a[1],a[2]!=0).unwrap();
        let style=|query| ffi::cp_session_styles(a[3],a[4]!=0,a[5],a[6],a[7],query).unwrap();
        let first=style(0);
        let choice=if first==2 {style(1+u32::from(a[8]!=0))} else {first};
        let effects=ffi::cp_session_effects(a[9],a[10],a[11]!=0).unwrap();
        let got=(u64::from(tasks),u64::from(first==2),u64::from(choice),u64::from(effects));
        assert_eq!(got,want,"prepare {trial} {select} {data} {a:?}");
        totals[0]+=tasks&1;
        totals[1]+=tasks>>1;
        totals[2]+=u32::from(first==2);
        totals[3]+=choice;
        totals[4]+=u32::from(effects);
    }
    print!("1000000 ");
    for total in totals {print!("{total} ");}
}

fn differential_agenda() {
    use std::collections::BTreeSet;
    let mut rng=Seed(0xda7a55c014fd);
    let mut k=host::Session::new(1).unwrap();
    k.create(0).unwrap();
    assert_eq!(k.send(0,0,&[],&[],&mut [0,1,1,u32::MAX as u64,0,0,0,0,0,0]).unwrap(),0);
    let mut calls=0usize;
    let mut deferred=0usize;
    let mut duplicates=0usize;
    let mut popped=0usize;
    for batch in 0..8192 {
        let n=1+rng.next()%1024;
        let mut active=BTreeSet::<u64>::new();
        let mut later=Vec::new();
        let mut call=|op:u32,rows:&[u64]| {
            let mut msg=[0u64;10];
            if op==103 {msg[0]=n;}
            let status=k.send(0,op,&[],rows,&mut msg).unwrap();
            assert_eq!(status,0,"agenda batch {batch} step {calls} op {op} len {n} {rows:?}");
            calls+=1;
            msg[0]
        };
        call(103,&[]);
        for phase in 0..2 {
            for _ in 0..32 {
                let mut wake=[0u64;12];
                let loan=&mut wake[..(rng.next()%13) as usize];
                for id in loan.iter_mut() {
                    *id=rng.next()%n;
                    duplicates+=usize::from(!active.insert(*id));
                }
                call(104,loan);
                for _ in 0..rng.next()%6 {
                    let head=active.pop_first();
                    assert_eq!(call(105,&[]),head.unwrap_or(u64::MAX),"agenda batch {batch} phase {phase} {n} {loan:?}");
                    if let Some(id)=head {
                        popped+=1;
                        if phase==0 && rng.next()%3==0 {
                            later.push(id);
                            call(106,&[id]);
                            deferred+=1;
                        }
                    }
                }
            }
            if phase==0 || batch%2==0 {
                while let Some(id)=active.pop_first() {
                    assert_eq!(call(105,&[]),id,"finish batch {batch} phase {phase} {n}");
                    popped+=1;
                }
                assert_eq!(call(105,&[]),u64::MAX);
            }
            if phase==0 {
                call(107,&[]);
                active.extend(later.drain(..));
            }
        }
        // Every other batch closes while there may still be active work.
        call(108,&[]);
    }
    print!("{calls} {popped} {duplicates} {deferred} ");
}

include!("region_reference.rs");
fn differential_region() {
    use std::collections::BTreeSet;
    let mut rng=Seed(0xda7a55c014fe);
    let mut hits=0;
    let mut pages=0;
    let mut repeat=0;
    let mut modes=[0;3];
    for trial in 0..1_000_000 {
        let n=if trial%1024==0 {250} else {rng.next()%14};
        let m=if trial%1024==0 {1024} else {rng.next()%40};
        let id=|v:u64| if v&1==0 { v } else { (v>>1)&255 };
        let mut changed=(0..n).map(|_|id(rng.next())).collect::<BTreeSet<_>>();
        let mut loan=changed.iter().copied().collect::<Vec<_>>();
        loan.push(0);
        let clock=id(rng.next());
        let tick=rng.next()&1==1;
        if tick {repeat+=usize::from(!changed.insert(clock));}
        let size=ffi::cp_session_changes(&mut loan,tick,clock).unwrap();
        assert_eq!(size as usize,changed.len());
        loan.truncate(size as usize);
        assert!(loan.iter().eq(changed.iter()));
        let reads=(0..m).map(|_|id(rng.next())).collect::<BTreeSet<_>>();
        let mut at=0;
        let width=(1+rng.next()%32) as usize;
        while at<size {
            let from=loan[at as usize];
            let page=reads.range(from..).copied().take(width).collect::<Vec<_>>();
            let next=ffi::cp_session_probe(&loan,at,&page).unwrap();
            assert!(next>at);
            at=next;
            pages+=1;
        }
        let hit=at==u32::MAX;
        assert_eq!(hit,changed.iter().any(|k| reads.contains(k)),"region trial {trial}");
        hits+=usize::from(hit);
        let select=rng.next() as u32;
        let flags=rng.next();
        let flag=|bit:u32| flags>>bit&1!=0;
        let expected=gate(select,flag(0),hit,flag(1),flag(2),flag(3),flag(4));
        let result=ffi::cp_session_region(select,flag(0),hit,flag(1),flag(2),flag(3),flag(4)).unwrap();
        assert_eq!(expected,result);
        let mode=ffi::cp_session_render(hit,flag(5),flag(6),flag(7)).unwrap();
        assert_eq!(mode,render(hit,flag(5),flag(6),flag(7)));
        modes[mode as usize]+=1;
    }
    print!("1000000 {hits} {pages} {repeat} {} {} {} ",modes[0],modes[1],modes[2]);
}

fn differential_values() {
    use exact_core_eval::{Scope,Step,Trap};
    use exact_plan::SlotsId;

    struct Snapshot { param:Value, root:Value, stored:Option<(SlotsId,Value,usize)> }
    impl Scope for Snapshot {
        fn executable(&self,_:u32)->Option<std::rc::Rc<[Step]>> {None}
        fn cut(&self,_:Option<u32>)->Option<u16> {None}
        fn slot(&mut self,slot:SlotsId,_:usize)->Result<Value,Trap> {
            assert_eq!(slot.0,0);
            Ok(self.root.clone())
        }
        fn param(&self,index:u16,_:usize)->Result<Value,Trap> {
            assert_eq!(index,0);
            Ok(self.param.clone())
        }
        fn store(&mut self,slot:SlotsId,v:Value,pc:usize)->Result<(),Trap> {
            assert!(self.stored.replace((slot,v,pc)).is_none());
            Ok(())
        }
    }

    let plan=contract::compile("component App:\n  state a = 1\n  state b = 2\n  view:\n    text \"ok\"\n").unwrap();
    let mut rng=Seed(0xda7a55c014ff);
    // Each body loads param 0 and possibly root 0. Exercise construction
    // and projection, text comparison and concatenation and nested tags.
    let tails:&[&[u8]]=&[&[],&[5],&[6,0,0,0,0,14,2,0,0,0],&[6,0,0,0,0,28],
        &[6,0,0,0,0,24],&[12,1,0],&[32],&[6,0,0,0,0,21]];
    let mut total=0;
    let mut bytes=0;
    let mut pair=0;
    for (kind,tail) in tails.iter().enumerate() {
        let code=[&[9,0,0][..], *tail, &[34,1,0,0,0,40]].concat();
        let body=exact_core_eval::lower(&code).unwrap();
        for trial in 0..125_000 {
            let param=match kind {
                3|4=>rng.text(),
                5=>Value::record(vec![Value::Unit,rng.value(3)]),
                6=>Value::some(rng.value(3)),
                _=>rng.value(3),
            };
            let root=match kind {
                3|4=>rng.text(),
                7=>param.clone(),
                _=>rng.value(2),
            };
            let mut input=param.to_bytes();
            let mut keys=vec![1,0x900000000,input.len() as u64];
            if tail.first()==Some(&6) {
                input.extend(root.to_bytes());
                keys.extend([0x600000000,input.len() as u64]);
                pair+=1;
            }
            let mut scope=Snapshot {param,root,stored:None};
            exact_core_eval::run(&body,&plan,&mut scope).unwrap();
            let (slot,value,pc)=scope.stored.unwrap();
            let mut stores=[0;3];
            let mut output=[0;2310];
            let mut msg=[7,8,1,1,2,1,77];
            let status=ffi::cp_session_values(&code,&input,&keys,&mut msg,&mut stores,&mut output).unwrap();
            assert_eq!(status,0,"values mode {kind} trial {trial}");
            assert_eq!(msg[6],u64::from(kind==0),"origin mode {kind} trial {trial}");
            let expected=value.to_bytes();
            assert_eq!(&msg[..2],&[1,expected.len() as u64]);
            assert_eq!(stores,[slot.0 as u64,msg[1],(7u64<<32)|pc as u64]);
            assert_eq!(&output[..expected.len()],&expected,"values mode {kind} trial {trial}");
            bytes+=expected.len();
            total+=1;
        }
    }
    let records=contract::compile(r#"type Label = { name: string }
type Entry = { label: Label, seen: bool }
component App:
  state model = Entry(label=Label(name="first"), seen=false)
  state copy = Label(name="initial")
  view:
    text model.label.name
"#).unwrap();
    let mut rng=Seed(0xda7a55c01502);
    let mut constructed=0;
    let mut wire=0;
    let mut count=0;
    for nested in [false,true] {
        let mut code=vec![9,0,0,13];
        let label=records.slots[1].ty.0;
        let entry=records.slots[0].ty.0;
        code.extend(label.to_le_bytes());
        if nested {
            code.extend([6,0,0,0,0,13]);
            code.extend(entry.to_le_bytes());
        }
        code.extend([34,1,0,0,0,40]);
        let body=exact_core_eval::lower(&code).unwrap();
        let kind=|id:u32| (13u64<<32)|u64::from(id);
        for trial in 0..500_000 {
            let param=rng.value(3);
            let root=rng.value(2);
            let mut input=param.to_bytes();
            let mut keys=vec![1,0x900000000,input.len() as u64,kind(label),1];
            if nested {
                input.extend(root.to_bytes());
                keys.extend([0x600000000,input.len() as u64,kind(entry),2]);
            }
            let mut scope=Snapshot {param,root,stored:None};
            exact_core_eval::run(&body,&records,&mut scope).unwrap();
            let (slot,value,pc)=scope.stored.unwrap();
            let mut stores=[0;3];
            let mut output=[0;2310];
            let mut msg=[7,8,1,1,2,1,77];
            assert_eq!(ffi::cp_session_values(&code,&input,&keys,&mut msg,&mut stores,&mut output).unwrap(),0,
                       "record nested {nested} trial {trial}");
            let expected=value.to_bytes();
            assert_eq!(&msg[..2],&[1,expected.len() as u64]);
            assert_eq!(stores,[slot.0 as u64,msg[1],(7u64<<32)|pc as u64]);
            assert_eq!(&output[..expected.len()],&expected,"record nested {nested} trial {trial}");
            assert_eq!(msg[6],0);
            wire+=expected.len();
            constructed+=1+usize::from(nested);
            count+=1;
        }
    }
    print!("{count} {constructed} {wire} ");
    print!("{total} {pair} {bytes} ");
}

fn differential_active() {
    // Match the Cell<Option<u32>> and reverse lookup in the source.
    let mut rng=Seed(0xda7a55c01500);
    let mut k=host::Session::new(1).unwrap();
    k.create(0).unwrap();
    assert_eq!(k.send(0,0,&[],&[],&mut [0,1,1,u32::MAX as u64,0,0,0,0,0,0]).unwrap(),0);
    let mut current=None;
    let mut positions=Vec::new();
    let mut seen=[0u32;5];
    for step in 0..1_000_000 {
        let slot=rng.next()%16;
        let pc=rng.next()&0xffffffff;
        let op=match rng.next()%12 {
            0|1 if current.is_none()=>113,
            1|2 if current.is_some()=>115,
            3=>41,
            4..=7=>40,
            _=>114,
        };
        let mut msg=[0;10];
        msg[0]=slot;
        msg[1]=pc;
        if op==113 { msg[0]=match step%7 {0=>0,1=>0xffffffff,_=>rng.next()&0xffffffff}; }
        let action=msg[0];
        let status=k.send(0,op,&[],&[],&mut msg).unwrap();
        assert_eq!(status,0,"step {step} op {op}");
        match op {
            113=>{ current=Some(action); positions.clear(); seen[0]+=1; }
            115=>{ current=None; seen[1]+=1; }
            41=>positions.clear(),
            40=>{
                let expected=positions.iter().rev().find(|(id,_)| *id==slot).map(|p|p.1);
                assert_eq!((msg[0]!=0).then_some(msg[1]),expected,"site at {step}");
                seen[2]+=1;
            }
            114=>{
                if let Some(id)=current {
                    let site=(id<<32)|pc;
                    positions.push((slot,site));
                    assert_eq!(&msg[..2],&[1,site]);
                    seen[3]+=1;
                } else {
                    assert_eq!(msg[0],0);
                    seen[4]+=1;
                }
            }
            _=>unreachable!(),
        }
    }
    print!("1000000 ");
    for n in seen { print!("{n} "); }
}

fn differential_prefix() {
    // Match set_slots_direct plus the input to data.mutations and
    // settlement. Interleave write sites to scramble sparse arena order.
    let mut rng=Seed(0xda7a55c01501);
    let mut k=host::Session::new(1).unwrap();
    k.create(0).unwrap();
    assert_eq!(k.send(0,0,&[],&[],&mut [0,1,1,u32::MAX as u64,0,0,0,0,0,0]).unwrap(),0);
    let mut pending=Vec::<(u64,u64,u64)>::new();
    let mut seen=[0u32;5];
    for step in 0..1_000_000 {
        let id=match rng.next()%32 { 31=>u32::MAX as u64, i=>i };
        let kind=rng.next()%5;
        let bits=match kind { 1=>rng.next(), 2=>rng.next()&1, _=>0 };
        let mut msg=[0;65];
        msg[..3].copy_from_slice(&[id,bits,kind]);
        let op=match rng.next()%24 {
            0=>32,
            1=>41,
            2..=6=>{ msg[1]&=0xffffffff; 39 },
            7..=13=>117,
            _=>116,
        };
        let size=if op==117 {1+2*pending.len()} else {10};
        assert_eq!(k.send(0,op,&[],&[],&mut msg[..size]).unwrap(),0,"step {step}");
        match op {
            32=>{pending.clear(); seen[0]+=1;}
            116=>{
                let at=if let Some(i)=pending.iter().position(|row|row.0==id) {
                    pending[i]=(id,bits,kind);
                    seen[1]+=1;
                    i
                } else {
                    pending.push((id,bits,kind));
                    seen[2]+=1;
                    pending.len()-1
                };
                assert_eq!(msg[0],at as u64);
            }
            117=>{
                assert_eq!(msg[0],pending.len() as u64);
                for (i,&(slot,raw,tag)) in pending.iter().enumerate() {
                    assert_eq!(&msg[1+i*2..3+i*2],&[(tag<<32)|slot,raw],"step {step}");
                    seen[4]+=1;
                }
                seen[3]+=1;
            }
            _=>(),
        }
        let mut read=[0;10];
        read[0]=id;
        assert_eq!(k.send(0,31,&[],&[],&mut read).unwrap(),0);
        if let Some((pos,(_,bits,kind)))=pending.iter().enumerate().find(|(_,row)|row.0==id) {
            assert_eq!(read[..4],[1,*bits,pos as u64,*kind],"lookup {step}");
        } else {assert_eq!(read[0],0);}
    }
    print!("1000000 ");
    for n in seen { print!("{n} "); }
}

fn differential_pool() {
    // Read after every write, including a failed canonical import.
    // The failed import must not replace the previous handle.
    let mut rng=Seed(0xda7a55c01503);
    let mut k=host::Session::new(1).unwrap();
    k.create(0).unwrap();
    assert_eq!(k.send(0,0,&[],&[],&mut [0,1,1,u32::MAX as u64,0,0,0,0,0,0]).unwrap(),0);
    let mut view=Vec::<(u64,Vec<u8>)>::new();
    let mut seen=[0u64;6];
    for step in 0..1_000_000 {
        let id=rng.next()%16;
        let mut msg=[0u64;10];
        msg[0]=id;
        let choice=rng.next()%24;
        if choice==0 {
            assert_eq!(k.send(0,32,&[],&[],&mut msg).unwrap(),0);
            view.clear();
            seen[0]+=1;
        } else {
            let item=match choice {
                1=>Value::Unit,
                2..=4=>rng.text(),
                5=>Value::str(&"long text ⏰".repeat(12)),
                6..=11=>Value::some(rng.value(3)),
                12..=17=>Value::list(vec![rng.value(3),rng.value(2)]),
                _=>Value::record(vec![rng.value(2),rng.text(),rng.value(2)]),
            };
            let mut raw=item.to_bytes();
            let op=if choice==1 { raw.clear(); msg[2]=3; 116 } else { 118 };
            let status=k.send(0,op,&raw,&[],&mut msg).unwrap();
            if op==118 && Value::from_bytes(&raw).is_err() {
                assert_eq!(status,12,"pool refusal {step}");
                seen[1]+=1;
            } else {
                assert_eq!(status,0,"pool step {step}");
                let pos=if let Some(i)=view.iter().position(|row|row.0==id) {
                    seen[2]+=1;
                    view[i].1=raw;
                    i
                } else {
                    seen[3]+=1;
                    view.push((id,raw));
                    view.len()-1
                };
                assert_eq!(msg[0],pos as u64);
            }
        }
        let bytes=view.iter().find(|row|row.0==id).map_or(&[][..],|row|row.1.as_slice());
        let mut read=[0;10];
        read[0]=id;
        assert_eq!(k.send(0,31,&[],&[],&mut read).unwrap(),0);
        if let Some(pos)=view.iter().position(|row|row.0==id) {
            let kind=if bytes.is_empty(){3}else{5};
            assert_eq!(read[..4],[1,0,pos as u64,kind],"lookup {step}");
        } else {assert_eq!(read[0],0);}
        msg.fill(u64::MAX);
        msg[0]=id;
        assert_eq!(k.send(0,119,&[],&[],&mut msg).unwrap(),0);
        assert_eq!(msg[0],bytes.len() as u64,"pool read {step}");
        let mut larger=Vec::new();
        let data=if bytes.len()>72 {
            assert_eq!(msg[1],u64::MAX);
            seen[4]+=1;
            larger.resize(1+bytes.len().div_ceil(8),0);
            larger[0]=id;
            assert_eq!(k.send(0,119,&[],&[],&mut larger).unwrap(),0);
            assert_eq!(larger[0],bytes.len() as u64);
            &larger[1..]
        } else { &msg[1..] };
        for (i,word) in bytes.chunks(8).enumerate() {
            let mut padded=[0;8];
            padded[..word.len()].copy_from_slice(word);
            assert_eq!(data[i],u64::from_le_bytes(padded),"pool {step} word {i}");
        }
        seen[5]+=bytes.len() as u64;
    }
    print!("1000000 ");
    for n in seen { print!("{n} "); }
}
