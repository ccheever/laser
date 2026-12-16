pub(super) fn scan(
    cx: &mut LowerCx,
    file: &File,
    root: &Component,
    design: &exact_forma::Design,
    declared: &Arc<rows::Declared>,
    typing: impl FnOnce() -> rows::Typing,
    declaration_arms: &HashSet<(u32, u8)>,
    carried_rows: &[Attr],
) -> Said {
    let request = crate::ffi::cl_theme_retained_scan(
        cx.keep_design_scan,
        cx.stops_at_refusal(),
        0,
        0,
        0,
        &[],
    )
    .unwrap();
    if request == 0 {
        return Read::of_lite(file, root).bind(design);
    }
    let typing = typing();
    let views = crate::native_typed::declarations(cx);
    fn packet(views: &std::collections::BTreeMap<String, crate::DeclaredView>) -> Vec<u8> {
        fn count(buf: &mut Vec<u8>, n: usize) {
            buf.extend(u32::try_from(n).unwrap().to_le_bytes());
        }
        fn text(buf: &mut Vec<u8>, s: &str) {
            count(buf, s.len());
            buf.extend(s.as_bytes());
        }
        // A self-delimiting structural loan. Preserve numeric variants
        // and array order. Object equality is independent of key order.
        fn object(buf: &mut Vec<u8>, map: &serde_json::Map<String, serde_json::Value>) {
            count(buf, map.len());
            let mut fields: Vec<_> = map.iter().collect();
            fields.sort_unstable_by_key(|(name, _)| *name);
            for (key, value) in fields {
                text(buf, key);
                json(buf, value);
            }
        }
        fn json(buf: &mut Vec<u8>, value: &serde_json::Value) {
            use serde_json::Value::*;
            match value {
                Null => buf.push(0),
                Bool(v) => buf.push(1 + u8::from(*v)),
                Number(n) => {
                    if let Some(x) = n.as_u64() {
                        buf.push(3);
                        buf.extend(x.to_le_bytes());
                    } else if let Some(x) = n.as_i64() {
                        buf.push(4);
                        buf.extend(x.to_le_bytes());
                    } else {
                        buf.push(5);
                        let x = n.as_f64().unwrap();
                        buf.extend(if x == 0.0 { 0.0f64 } else { x }.to_le_bytes());
                    }
                }
                String(s) => { buf.push(6); text(buf, s); }
                Array(items) => {
                    buf.push(7);
                    count(buf, items.len());
                    for item in items { json(buf, item); }
                }
                Object(map) => { buf.push(8); object(buf, map); }
            }
        }
        let mut bytes = Vec::new();
        for (name, v) in views {
            text(&mut bytes, name);
            text(&mut bytes, &v.extension);
            count(&mut bytes, v.props.len());
            for (key, value) in &v.props {
                text(&mut bytes, key);
                text(&mut bytes, value);
            }
            count(&mut bytes, v.required.len());
            for key in &v.required {
                text(&mut bytes, key);
            }
            object(&mut bytes, &v.defaults);
            count(&mut bytes, v.events.len());
            for (key, args) in &v.events {
                text(&mut bytes, key);
                count(&mut bytes, args.len());
                for arg in args {
                    text(&mut bytes, arg);
                }
            }
        }
        bytes
    }
    let keys = cx.design_scan.as_ref().map(|s| {
        let (old,names,rows,faces,past,current)=rows::design_declarations(&s.declared,declared);
        let n=rows.len()/3;
        let changed=crate::ffi::cl_theme_declared_changed(old,&names,&rows,&faces,&past,&current,
            &mut vec![0;names.len()],&mut vec![0;16*n],&mut vec![0;12*n]).unwrap();
        assert_ne!(changed,u32::MAX);
        [changed,0,0,1,1]
    });
    let prior = cx
        .design_scan
        .as_ref()
        .map_or_else(Vec::new, |s| packet(&s.views));
    let old = cx
        .design_scan
        .as_ref()
        .map_or(&[][..], |s| s.carried_rows.as_slice());
    let (ids, _) =
        super::design_packet::keys(old.iter().chain(carried_rows).map(|a| (a.name.as_str(), 0)));
    let mut previous = Vec::new();
    let mut live = Vec::new();
    for (i, a) in old.iter().enumerate() {
        previous.extend([ids[i], 0, u32::from(a.written), 0]);
    }
    for (i, a) in carried_rows.iter().enumerate() {
        let other = old.get(i);
        live.extend([
            ids[old.len() + i],
            u32::from(other.map(|r| r.span) != Some(a.span)),
            u32::from(a.written),
            u32::from(other.map(|r| &r.value) != Some(&a.value)),
        ]);
    }
    let mut intent = [0; 6];
    let action = crate::ffi::cl_theme_retained_inputs(
        0,
        super::design_doc::sources(file)[2],
        cx.stops_at_refusal(),
        keys.as_ref().map_or(&[], |x| &x[..]),
        &prior,
        &packet(&views),
        &previous,
        &live,
        &mut vec![0; old.len() * 4],
        &mut intent,
    )
    .unwrap();
    assert_ne!(action, u32::MAX);
    let offer = cx.design_scan.take();
    let scan = if intent[0] == 1 {
        offer.unwrap()
    } else {
        let mut read = Read::of(cx, file, root, declared, &typing, declaration_arms);
        let rows = rows::grouped(std::mem::take(&mut read.rows));
        DesignScan {
            declared: declared.clone(),
            views,
            carried_rows: carried_rows.to_vec(),
            read,
            rows,
        }
    };
    let said = scan.read.bind(design);
    let mut capture = [0; 3];
    // Slot zero now holds the result of binding this read to this design.
    let result = crate::ffi::cl_theme_commit_scan(
        0, cx.stops_at_refusal(), action, 0,
        keys.as_ref().map_or(&[], |x| &x[..]), &intent, &mut capture,
    ).unwrap();
    assert_eq!(result, 0);
    assert_eq!(capture[0], intent[0]);
    if capture[1] != 0 {
        cx.rows = scan.rows.clone();
    }
    if capture[2] != 0 {
        cx.left = scan.read.left.clone();
    }
    cx.design_scan = Some(scan);
    said
}
