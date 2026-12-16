// A writer can receive Some(Ref { file: 0, .. }) even though its
// reader will reject the resulting reference. Compare both operations.
pub(super) fn list_roots() {
    list_boundaries();
    use web::{parts::table::Ref, runs::RunFile};
    let (mut slot, _) = layout_inputs::pair(0);
    slot.commit = 2;
    for (i, file) in [Some(0), Some(3), None, Some(u32::MAX)].into_iter().enumerate() {
        let mut layout = Layout {
            store: 7,
            commit: 2,
            files: vec![RunFile::stated(20, 1, 0, 0)],
            ..Layout::default()
        };
        layout.list.root = file.map(|file| Ref { file, offset: 4096, checksum: 9 });
        layout.list.count = u32::from(file.is_some());
        for head in [false, true] {
            let bytes = web::layout_slot_bytes(slot, head, &layout);
            assert_eq!(bytes.len(), UNIT);
            let accepted = if head { web::head_layout(&bytes) } else { web::read_layout(&bytes) };
            case("layout", 20 + i * 2 + usize::from(head));
            println!("\tvar s: FixedArray[u64,25]=fixed_new()\n\tvar f: FixedArray[u64,33]=fixed_new()");
            println!("\tvar held: FixedArray[u32,1]=fixed_new()\n\tvar b: FixedArray[u8,4096]=fixed_new()");
            for (j, value) in words(slot).into_iter().enumerate() {
                if value != 0 { println!("\ts[{j}]={value}"); }
            }
            println!("\tf[0]=7\n\tf[2]=2\n\tf[8]=1\n\tf[27]=20\n\tf[28]=1");
            if let Some(r) = layout.list.root {
                println!("\tf[4]={}\n\tf[5]={}\n\tf[6]={}\n\tf[7]=1\n\tf[32]=1", r.file, r.offset, r.checksum);
            }
            println!("\tif not sw_layout_slot_bytes(s: s.as_slice(), head: {head}, fields: f.as_slice(), held: held.as_slice().take(0), hydrated: false, edit dst: b.as_mut_slice()): return false");
            println!("\tif sa_compare(a: b.as_slice(), b: {})!=0: return false", literal(&bytes));
            let kind = format::kind(&bytes).map(u32::from).unwrap_or_else(status);
            let slot_ok = web::read_slot(&bytes, head).is_some();
            println!("\tif sw_kind(b.as_slice())!={kind}: return false");
            println!("\tif sw_read_slot(b: b.as_slice(), head: {head}, edit s: s.as_mut_slice())!={slot_ok}: return false");
            println!("\treturn sw_read_layout(b: b.as_slice(), head: {head}, edit fields: f.as_mut_slice())=={}", accepted.is_some());
        }
    }
}

fn list_boundaries() {
    // At 272 bytes a zero-file root has its entire 20-byte list area.
    let (slot, empty) = layout_inputs::pair(0);
    let bytes = web::layout_slot_bytes(slot, false, &empty);
    case("edges_layout", 30);
    println!("\tlet data={}\n\tvar f: FixedArray[u64,707]=fixed_new()", literal(&bytes[..273]));
    for end in [271, 272, 273] {
        let ok = web::read_layout(&bytes[..end]).is_some();
        println!("\tif sw_read_layout(b: data.take({end}), head: false, edit fields: f.as_mut_slice())!={ok}: return false");
    }
    println!("\treturn true");

    let (_, mut full) = layout_inputs::pair(web::LISTED_FILES);
    full.list.root = Some(web::parts::table::Ref { file: 3, offset: 4096, checksum: 9 });
    full.list.count = 1;
    let bytes = web::layout_slot_bytes(slot, true, &full);
    let layout = web::head_layout(&bytes).unwrap();
    case("edges_layout", 31);
    println!("\tlet data={}\n\tvar f: FixedArray[u64,707]=fixed_new()", literal(&bytes));
    println!("\tif not sw_read_layout(b: data, head: true, edit fields: f.as_mut_slice()): return false");
    println!("\treturn f[8]=={} and f[4]=={} and f[7]=={}", layout.files.len(),
             layout.list.root.unwrap().file, layout.list.count);
}
