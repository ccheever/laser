// Borrow the recursive Rust Shape as flat, indexed K rows. The K side
// constructs the Data nodes and writes all fields of the canonical form.
fn declaration(s: &Shape, parent: u32, tag: u32, rows: &mut Vec<GcSavesDeclaration>) {
    use Shape::*;
    let (kind,id,count) = match s {
        Bool => (0,0,0), U8 => (1,0,0), U16 => (2,0,0), U32 => (3,0,0),
        U64 => (4,0,0), I8 => (5,0,0), I16 => (6,0,0), I32 => (7,0,0),
        I64 => (8,0,0), F32 => (9,0,0), F64 => (10,0,0), Str(_) => (11,0,0),
        Seq(..) => (12,0,0), Array(_,n) => (13,0,*n), Option(_) => (14,0,0),
        Record(r) => (15,r.id,save_count(r.fields.len())),
        Enum(e) => (16,e.id,save_count(e.variants.len())),
    };
    let p=save_count(rows.len());
    rows.push(GcSavesDeclaration{kind,id,count,tag,parent});
    match s {
        Seq(a,_) | Array(a,_) | Option(a) => declaration(a,p,0,rows),
        Record(r) => for f in &r.fields { declaration(&f.shape,p,f.tag,rows); },
        Enum(e) => for v in &e.variants {
            let at=save_count(rows.len());
            rows.push(GcSavesDeclaration{kind:17,id,count:save_count(v.fields.len()),tag:v.tag,parent:p});
            for f in &v.fields { declaration(&f.shape,at,f.tag,rows); }
        },
        _ => {}
    }
}

fn wire(d: &Description) -> Vec<u8> {
    let mut rows=Vec::new();
    let mut ids=Vec::new();
    declaration(&d.arguments,u32::MAX,0,&mut rows);
    for (id,s) in d.columns.iter().chain(&d.resources) {
        ids.push(*id);
        declaration(s,u32::MAX,0,&mut rows);
    }
    // A tagged record is the widest node (4+1+8+4 bytes).
    let mut dst=vec![0;24+8*(ids.len()+d.content.len())+17*rows.len()];
    let n=k::gc_saves_description(d.tick_rate,d.chance,&d.content,&ids,
        save_count(d.columns.len()),&rows,&mut vec![0;8*rows.len()],&mut dst).unwrap();
    assert!(n as usize<=dst.len());
    dst.truncate(n as usize);
    dst
}
