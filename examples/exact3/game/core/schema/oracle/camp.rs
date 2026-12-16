// Append to a scratch copy of data.rs for access to Camp's private types.
#[allow(dead_code, unused_imports)]
mod gc {
    include!(env!("SCHEMA_ABI"));
}
include!(concat!(env!("SCHEMA_DIR"), "/oracle/adapter/shapes.rs"));

fn check_runs<T>(id: u64, owned: bool, rows: Vec<Vec<u8>>) {
    let reg = Camp::registration();
    let (entry, shape) = reg.saved_column(id).unwrap();
    let specs=[id,std::mem::size_of::<T>() as u64,std::mem::align_of::<T>() as u64,
               0,owned as u64,std::mem::needs_drop::<T>() as u64];
    let mut layout=[0;5];
    assert_eq!(gc::gc_schema_columns(&specs,64,isize::MAX as u64,&mut layout).unwrap(),1);
    let payload=layout[3]-layout[2];
    assert_eq!(payload,(entry.kind)(64).page_bytes());
    let mut header = data::Writer::new();
    shape.encode(&mut header);
    let mut caps = vec![];
    capacities(&shape, &mut caps);
    for chunk in [1, 63, 64, 65, 349, 350, 511, 512, 513, 699, 700] {
        if chunk > rows.len() {
            continue;
        }
        let src = rows[..chunk].concat();
        let mut writer = data::Writer::new();
        let n = reg
            .read_rows(id, chunk as u32, &src, &mut writer)
            .unwrap()
            .unwrap();
        let mut scratch = vec![0; src.len()];
        let r = gc::gc_registration_read_rows(
            header.as_bytes(),
            &caps,
            chunk as u32,
            &src,
            true,
            payload,
            layout[2],
            &mut vec![0; 8 * caps.len()],
            &mut scratch,
        )
        .unwrap();
        assert_eq!(r.code, 0);
        assert_eq!(r.written as usize, n);
        assert_eq!(writer.as_bytes(), &scratch);
        println!("run {chunk} {n}");
    }
}

fn capture(s: &Sim) {
    let world = s.world();
    let packs = world
        .query::<&Pack>()
        .iter()
        .map(|(_, v)| encode(v))
        .collect::<Vec<_>>();
    let fighters = world
        .query::<&Fighter>()
        .iter()
        .map(|(_, v)| encode(v))
        .collect::<Vec<_>>();
    assert_eq!((packs.len(), fighters.len()), (700, 350));
    check_runs::<Pack>(Pack::ID, true, packs);
    check_runs::<Fighter>(Fighter::ID, false, fighters);
    check_save(s,&s.save_uncompressed());
    check_save(s,&s.save());
}

fn main() {
    let mut s = Sim::new::<Camp>((), 2, Identity::default()).unwrap();
    s.hold_confirmation();
    capture(&s);
    s.step(3);
    let checkpoint = s.checkpoint();
    capture(&s);
    s.step(4);
    capture(&s);
    capture(&Sim::load::<Camp>(&s.save()).unwrap());
    s.restore(&checkpoint).unwrap();
    capture(&s);
    let mut opened = checkpoint.open();
    opened.step(4);
    s.step(4);
    capture(&opened);
    capture(&s);
    assert_eq!(opened.hash(), s.hash());
}

mod save_reader;

fn check_save(sim: &Sim, bytes: &[u8]) {
    let stock = save_reader::Parsed::read(bytes).unwrap();
    let mut loans = Vec::new();
    for (resource, id, shape) in [
        (false, Fighter::ID, Fighter::shape()),
        (false, Pack::ID, Pack::shape()),
        (true, Table::ID, Table::shape()),
    ] {
        let mut wire = data::Writer::new();
        shape.encode(&mut wire);
        let mut expanded = vec![0; 128 * 1024];
        let mut triples = [0; 96];
        let mut nodes = [0; 4096];
        let parsed = gc::gc_schema_section(bytes,id,resource,false,0,wire.as_bytes(),
            &mut triples,&mut nodes,&mut expanded).unwrap();
        assert_eq!(parsed.code,0);
        assert_eq!((parsed.tick,parsed.outbox),(sim.tick().0,stock.digest));
        let raw = match parsed.storage {
            0 => {
                let start=parsed.start as usize;
                std::borrow::Cow::Borrowed(&bytes[start..start+parsed.length as usize])
            }
            2 => {
                expanded.truncate(parsed.length as usize);
                std::borrow::Cow::Owned(expanded)
            }
            _ => panic!("unexpected content reference"),
        };
        let (entries,values)=if resource {(&stock.resources,&stock.resource_values)}
                             else {(&stock.columns,&stock.column_rows)};
        let index=entries.iter().position(|e|e.id==id).unwrap();
        assert_eq!(u32::from(entries[index].compact)*2,parsed.storage);
        assert_eq!(values[index].as_ref(),raw.as_ref());
        if resource {
            assert_eq!(raw[0],1);
            let mut out = vec![0;raw.len()-1];
            let got=gc::gc_schema_open_resource(1,id,wire.as_bytes(),&raw,1,true,&mut out).unwrap();
            assert_eq!((got.code,got.pos as usize),(0,raw.len()));
            assert_eq!(out,encode(&*sim.world().resource::<Table>()));
        }
        eprintln!("section {} {} {}",parsed.storage,resource,raw.len());
        loans.push(raw);
    }
    assert_eq!(loans.len(),3);
}
