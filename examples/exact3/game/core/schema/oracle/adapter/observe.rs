// Expose private methods to the same observation program in both scratch
// libraries. Each line prints the value returned to a caller of the API.
pub fn schema_observe<R: Resource + AsRef<[u8]>>(r: Registration, id: u64, value: R) {
    let core = r.lists()[0].id;
    let s = match registry::Schema::new(r) {
        Ok(s) => s,
        Err(e) => {
            println!("schema {e:?}");
            return;
        }
    };
    println!("schema ok");
    let registered = s.resources.iter().find(|r| r.id == R::ID).unwrap();
    let mut dst = vec![0; value.as_ref().len()];
    let ok = schema_bytes(registered.id, &value, &mut dst);
    println!("resource {ok} {dst:?}");
    println!("layout {:?}", s.check_layouts(Transform::shape()));
    println!("owner {}", matches!(s.owner(core), registry::Owner::Core));
    println!("cue {}", s.has_cue(CueKind::named("schema-observation")));
    println!("name {:?}", s.name(id));
    let kinds = s.kinds();
    println!("kinds {} {}", kinds[0].0 .0, kinds[0].1.len());
}
pub fn schema_marks<C: Stored + AsRef<[u8]>>(w: &mut World, e: Entity) {
    let key = engine::EngineKey::of(None);
    let marks = engine::marks(w, &key);
    println!("change {}", marks.changed::<C>(Revision(0)).count());
    println!(
        "pages {:?}",
        marks.changed_pages::<C>(Revision(0)).collect::<Vec<_>>()
    );
    {
        let pages = marks.pages::<C>();
        let rows = pages.rows();
        let page = pages.page(e.index as usize / rows).unwrap();
        let mask: Vec<_> = (0..rows / 64).map(|w| page.word(w)).collect();
        let bytes = pages.get(e.index).unwrap().as_ref();
        let mut dst = vec![0; bytes.len()];
        let n = schema_fetch(C::ID, e.index, rows as u32, &mask, bytes, &mut dst);
        println!("fetch {n} {dst:?}");
    }
    println!("activity {:?}", marks.activity(Revision(0)));
    let denied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = engine::get_mut::<C>(w, &key, e);
    }));
    match denied {
        Ok(()) => println!("door allowed"),
        Err(p) => println!("door {:?}", p.downcast_ref::<String>().unwrap()),
    }
}

pub fn schema_args<G: Game<Args = u32>>() {
    let calls = crate::sim::Calls::of::<G>();
    let mut w = data::Writer::new();
    (calls.encode_args)(&37u32, &mut w);
    println!("encoded {:?}", w.as_bytes());
    let found = (calls.args)(&17u32.to_le_bytes(), &data::Wire::default()).unwrap();
    println!("decoded {}", found.downcast_ref::<u32>().unwrap());
}

pub fn schema_digest<R: Resource>(w: &World) {
    let key = engine::EngineKey::of(None);
    let first = engine::resource_digest::<R>(w, &key);
    let second = engine::resource_digest::<R>(w, &key);
    println!("digest {first} {second}");
}
