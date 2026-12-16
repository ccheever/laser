// Inside the shared fixture module to reuse its Rust image builder and recorder.
pub fn edges() {
    use head_inputs::{base, one};
    let (mut slot,layout)=layout_inputs::pair(2);
    slot.store=head_inputs::store();
    let mut full=vec![0;7*UNIT];
    full[UNIT..2*UNIT].copy_from_slice(&web::layout_slot_bytes(slot,false,&layout));
    assert_eq!(web::read_slots(&full,slot.store).unwrap().layout.files.len(),2);
    selected_case(151,&full,Heads::Sound);
    let mut b = base([None, None]);
    b[..UNIT].copy_from_slice(&one(5, None));
    head_case(100, &b, Heads::Sound);
    let write = |at: usize, generation, durable, synced, end| {
        let mut h = web::read_slot(&one(generation, Some(2)), true).unwrap();
        h.durable = durable;
        h.synced = synced;
        h.ends[1] = end;
        (at * UNIT, web::slot_bytes(h, true))
    };
    for (i, (at, image)) in [
        write(3, 3, 0, true, 0),
        write(4, 4, 3, false, 1),
        write(5, 5, 3, true, 2),
        write(6, 5, 3, true, 2),
    ]
    .into_iter()
    .enumerate()
    {
        b[at..at + UNIT].copy_from_slice(&image);
        head_case(101 + i, &b, Heads::Twins);
    }
    let mut v = one(1, None);
    v.extend(format::header(1));
    for (i, n) in [0, UNIT, UNIT + 15, UNIT + 16].into_iter().enumerate() {
        let code = web::slots_version(&v[..n]).map(|_| 0).unwrap_or_else(status);
        case("edges_heads", i);
        println!("\tvar b: FixedArray[u8,4112]=fixed_new()");
        println!("\tlet p=sa_copy(edit dst: b.as_mut_slice(), pos: 0, src: {})",literal(&v[..16]));
        println!("\tlet q=sa_copy(edit dst: b.as_mut_slice(), pos: 4096, src: {})",literal(&v[UNIT..]));
        println!("\treturn sw_slots_version(b.as_slice().take({n}))=={code}");
    }
}
