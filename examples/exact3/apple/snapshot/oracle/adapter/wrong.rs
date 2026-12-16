let next=k::apple_snapshot_base(0,r.header.base,2).unwrap();
    // Only the host knows its overflow-checks flag. Preserve its panic
    // before publishing, including -C debug-assertions=no with checks on.
    if next==0 { let _=std::hint::black_box(r.header.base)+1; }
    r.header.base=next;
