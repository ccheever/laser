fn state() {
    use exact_core::sub_arena::{SubArenaId,PoisonLedger,PoisonState};
    use exact_sdui_wire::{WireNode,NodeAction,Frame,Profile,encode_frame,ScalarValue};
    println!("pub fn test_sh_state() -> bool:\n\tvar s: FixedArray[u64,9]=fixed_new()");
    let mut r=RemoteRegion::new(SubArenaId(50),0x1222_FACE_CAFE,[],["send".into()]);
    let mut host=WidgetHost::new(1222_500);
    println!("\ts[0]={}",r.active_stream_id);
    for (op,id,epoch) in [(1,0,0),(1,1,1),(2,1,0),(1,1,1),(1,2,2),(2,1,0),(1,3,3),(2,3,0),(1,4,4),(1,3,9),(2,u64::MAX,0),(1,u64::MAX,0)] {
        let mut err=0;
        if op==1 {err=r.begin_push_connection(id,epoch).err().map_or(0,|e|e as u32+1);}
        else {r.cancel_stream(id)}
        println!("\tif sh_stream(op: {op},id: {id},epoch: {epoch},edit s: s.as_mut_slice())!={err}: return false");
        println!("\tif s[0]!={} or s[1]!={}: return false",r.active_stream_id,r.active_stream_gen);
    }
    for i in 0..4 {
        println!("\tif sh_revision({i})!={}: return false",host.next_revision());
    }
    println!("\treturn sh_revision(0xffffffff)==1");
    let path=std::env::temp_dir().join("test-ledger");
    let mut ledger=FilePoisonLedger::new(&path);
    let entries=[((0x1234,u64::MAX),PoisonState{unblessed_attempts:3,quarantined:true}),((1,2),PoisonState{unblessed_attempts:1,quarantined:false})];
    ledger.save(&entries).unwrap();
    let bytes=std::fs::read(&path).unwrap();
    println!("pub fn test_sh_ledger() -> bool:\n\tvar t: FixedArray[u64,8]=fixed_new()\n\tvar b: FixedArray[u8,45]=fixed_new()");
    println!("\tlet bytes={}",literal(&bytes));
    println!("\tif sh_ledger_read(b: bytes,edit t: t.as_mut_slice())!=2: return false");
    for (i,((a,b),s)) in ledger.load().into_iter().enumerate(){
        for (j,x) in [a,b,s.unblessed_attempts as u64,s.quarantined as u64].into_iter().enumerate(){
            println!("\tif t[{}]!={x}: return false",4*i+j);
        }
    }
    println!("\tif sh_ledger_write(t: t.as_slice(),edit b: b.as_mut_slice())!=193273528320: return false\n\tif not b.as_slice().eq_at(0,bytes): return false");
    for i in 0..9 {
        let mut bad=bytes.clone();
        bad[i]^=0x80;
        std::fs::write(&path,&bad).unwrap();
        println!("\tif sh_ledger_read(b: {},edit t: t.as_mut_slice())!={}: return false",literal(&bad),ledger.load().len());
    }
    std::fs::remove_file(&path).unwrap();
    println!("\treturn as_u32(sh_ledger_write(t: t.as_slice(),edit b: b.as_mut_slice().take_mut(44)))==5");
    println!("pub fn test_sh_ffi() -> bool:");
    unsafe {
        use exact_sdui_host::ffi::*;
        let h=exact_sdui_host_create(99,0xABCD1234,844.);
        for cap in 0..=3 {
            let mut buf=[0;3];
            let mut n=0;
            for null in [false,true] {
                let ptr=if null {std::ptr::null_mut()} else {buf.as_mut_ptr()};
                let rc=exact_sdui_copy_last_texts_json(h,ptr,cap,&mut n);
                println!("\tif sh_copy(n: {n},capacity: {cap},null_dst: {null},event: false)!={rc}: return false");
            }
        }
        exact_sdui_host_destroy(h);
    }
    println!("\treturn true");
}
