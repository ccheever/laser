// Keep only in-range string IDs on a complete Command. The reader still
// receives truncated operands, unknown opcodes and every possible tag byte.
fn generated_links(mut p: exact_plan::Plan) -> (usize, usize, usize) {
    // Exhaust the 3 x 3 x 2^9 valid RequiredLinks records.
    let bit = |mask:usize, n:usize| ((mask & (1<<n))!=0).then_some(());
    let mut checked = 0;
    for mask in 0..512 {
        for requests in [None,Some(RequestFlag(false)),Some(RequestFlag(true))] {
            for lists in [None,Some(ListFlag(false)),Some(ListFlag(true))] {
                let r = RequiredLinks { requests, transport:bit(mask,0), router:bit(mask,1),
                    settings:bit(mask,2), lists, canvas:bit(mask,3), format:bit(mask,4),
                    geometry:bit(mask,5), surface_answer:bit(mask,6), keyframes:bit(mask,7),
                    components:bit(mask,8) };
                let mut rows = [255;14];
                let count = k::at_selection_required_rows(&link_words(r),&mut rows[..13]).unwrap() as usize;
                let actual = rows[..count].iter().map(|&id| NAMES[id as usize]).collect::<Vec<_>>();
                assert_eq!(required_rows(&r), actual);
                assert_eq!(rows[count],255);
                checked += 1;
            }
        }
    }
    let [reply, ..] = include!("at_link_plans.in");
    let reply = exact_plan::Plan::decode(&reply).unwrap();
    let mut random = Random(0x6c69_6e6b_735f_3031);
    let zero = Code { offset:0, len:0 };
    let node = p.nodes.get(0).unwrap();
    let binding = p.bindings.get(0).unwrap();
    let slot = p.slots[0].clone();
    let first = p.strings.len() as u32;
    for word in ["scrollIntoView", "scrollintoview", "exactTime", "exactSurface", "exactTransport", ""] {
        p.strings.push(word);
    }
    let mut plans = 0;
    let mut consultations = 0;
    let mut units = Vec::new();
    let mut result = [0; 11];
    for turn in 0..1_000_000 {
        plans += 1;
        let seed = random.0;
        p.router = (seed & 1 != 0).then_some(exact_plan::SlotsId(0));
        p.format = (seed & 2 != 0).then_some(exact_plan::SlotsId(0));
        let n = random.index(5);
        p.nodes.to_mut().resize(n, node);
        for row in p.nodes.to_mut() { row.node_type = [0,1,4,10][random.index(4)]; }
        p.bindings.to_mut().resize(random.index(6),binding);
        for b in p.bindings.to_mut() {
            b.id = [241, 77, 240, 78, 0][random.index(5)];
            b.kind = if random.index(3)==0 { BindingKind::Style } else { BindingKind::Prop };
        }
        p.slots.resize(random.index(4),slot.clone());
        for s in &mut p.slots {
            s.owner = (random.index(2)!=0).then_some(exact_plan::ArmsId(0));
            s.persist = random.index(2)!=0;
        }
        p.sources.resize(random.index(3),reply.sources[0].clone());
        p.resources.resize(random.index(3),reply.resources[0].clone());
        for s in &mut p.sources { s.name = StrId(first + random.index(6) as u32); }
        for r in &mut p.resources { r.source = StrId(first + random.index(6) as u32); }
        let pool = p.code.to_mut();
        pool.clear();
        units.clear();
        // Lone tags plus complete commands, a mixed-width instruction,
        // direct calls and an alias to the last emitted unit.
        pool.push(turn as u8);
        units.push(Code { offset:0, len:1 });
        for _ in 0..random.index(5) {
            let start = pool.len();
            for _ in 0..random.index(7) {
                match random.index(6) {
                    0 => {
                        pool.push(Opcode::Command as u8);
                        pool.extend((first + random.index(2) as u32).to_le_bytes());
                        pool.extend([6u16,7,8,263][random.index(4)].to_le_bytes());
                    }
                    1 => { pool.push(0); pool.extend(random.0.to_le_bytes()); }
                    2 => { pool.push(255); }
                    3 => pool.extend([33, random.index(256) as u8]),
                    _ => pool.extend([33,[1,29,30,31,32,42,43,44,49,50,51,59][random.index(12)]]),
                }
            }
            let size = pool.len()-start;
            let len = if random.index(3)==0 { random.index(size+1) } else { size };
            units.push(Code { offset:start as u32, len:len as u32 });
        }
        let body = units.pop().unwrap();
        p.derives.clear();
        p.derives.push(DerivesRow { name:StrId(0), ty:TypesId(0), owner:None,
                                   body, unsettled:random.index(3)!=0 });
        let last = Code { offset:pool.len() as u32, len:6 };
        pool.extend([Opcode::LoadDerive as u8,0,0,0,0,Opcode::Return as u8]);
        units.push(if seed & 4 != 0 { last } else { body });
        if seed & 8 != 0 { units.push(zero); }
        let origin = seed & 16 != 0;
        let account = seed & 32 != 0;
        let feed = |f: &mut dyn FnMut(Code)| units.iter().copied().for_each(f);
        let mut queried = false;
        let want = link_words(scan_required_links(&p,origin,||{ queried=true; account },feed));
        let v = views::project(&p);
        let l = views::links(&p,feed);
        let scan = |a, dst: &mut [u32]| k::at_selection_scan_required_links(
            &v.nodes, &v.bindings, &l.meta, &l.sources, &l.resources, &l.slots, &l.units,
            &v.derives, &p.code, &v.spans, &v.text, origin, a, dst).unwrap();
        result.fill(77);
        let first_step = scan(0,&mut result);
        assert_eq!(first_step,u32::from(queried),"account request turn={turn} seed={seed:#x} code={:?}",p.code);
        if queried {
            consultations += 1;
            assert_eq!(result,[77;11]);
            assert_eq!(scan(1+u32::from(account),&mut result),0);
        }
        assert_eq!(want,result,"turn={turn} seed={seed:#x} code={:?} units={:?} nodes={:?} bindings={:?} sources={:?} resources={:?} slots={:?}",
            p.code,l.units,v.nodes,v.bindings,l.sources,l.resources,l.slots);
    }
    (consultations, checked, plans)
}

// Repeated, reordered and unknown rows all occur. Header length,
// raw error text and both success strings are independent comparisons.
fn generated_registry() -> (usize,usize) {
    let mut random = Random(0x0172_6567_6973_7472);
    let mut valid = 0;
    let mut refusals = 0;
    let mut words = Vec::new();
    let mut keys = Vec::new();
    let mut ends = Vec::new();
    let mut dst = Vec::new();
    let invalid = ["", "Requests", "list_SEEK", "keyframe", "unknown name", "☃", "lists\0"];
    for turn in 0..1_000_000 {
        let seed = random.0;
        let kind = random.index(4);
        let clock = random.index(256) as u8;
        let account = random.index(2)==1;
        let borders = random.index(2)==1;
        let accessible = random.index(2)==1;
        let variant = if kind==0 { Registry::Ordinary } else {
            Registry::Origin { collection: [OriginCollection::Flat,OriginCollection::Projected,
                                OriginCollection::Notebook][kind-1], clock, account }
        };
        words.clear();
        ends.clear();
        keys.clear();
        for _ in 0..random.index(18) {
            let name = if random.index(23)==0 {
                invalid[random.index(invalid.len())]
            } else {
                NAMES[random.index(NAMES.len())]
            };
            words.push(name);
            keys.extend_from_slice(name.as_bytes());
            ends.push(keys.len() as u32);
        }
        let want = emit_registry(&words, accessible, variant, borders);
        let emit = |out: &mut [u8]| k::at_selection_emit_registry(
            &ends,&keys,accessible,kind as u32,clock,account,borders,out).unwrap();
        let need = usize::try_from(-emit(&mut [])).unwrap();
        dst.resize(need+1,88);
        dst[need]=88;
        assert_eq!(emit(&mut dst[..need]),need as i64);
        assert_eq!(dst[need],88);
        let header = u32::from_le_bytes(dst[..4].try_into().unwrap()) as usize;
        match want {
            Ok((c,swift)) => {
                valid+=1;
                assert_eq!(c.len(),header,"turn={turn} seed={seed:#x}");
                assert_eq!(&dst[4..4+header], c.as_bytes(),"turn={turn} seed={seed:#x}");
                assert_eq!(&dst[4+header..need],swift.as_bytes(),"turn={turn} seed={seed:#x}");
            }
            Err(e) => {
                refusals+=1;
                assert_eq!(header,0);
                assert_eq!(&dst[4..need],e.to_string().as_bytes(),"turn={turn} seed={seed:#x}");
            }
        }
    }
    (valid,refusals)
}
