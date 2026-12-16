// Binding controls for entries outside main.rs's randomized differential.
// Check a clean pass first, then replace one binding at a time with Ok(0).
// The source emitters compare complete bytes from the Rust recorders.
fn probe_bindings() {
    assert_eq!(ffi::scene_publication(&[0;14],0,b"Node",&[],&[],&[],false,&mut [0],&mut [0;256]).unwrap(),-2-("a change before any whole snapshot; publish whole first".len() as i64));
    assert_eq!(ffi::scene_membership(&[0,7],&[],&[0],false,&mut [0],&mut [0;256]).unwrap(),1);
    fn number(b:&mut &[u8])->usize {
        let n=u32::from_le_bytes(b[..4].try_into().unwrap());
        *b=&b[4..];
        n as usize
    }
    fn field<'a>(b:&mut &'a [u8])->&'a [u8] {
        let n=number(b);
        let (head,rest)=b.split_at(n);
        *b=rest;
        head
    }
    let mut dst=[0;17000];
    for (name,generate) in [
        ("motion_source",ffi::scene_generate_motion as fn(&[u32],u32,&mut [u8])->_),
        ("shadow_source",ffi::scene_generate_shadow),
        ("exgl_source",ffi::scene_generate_exgl),
    ] {
        let bytes=std::fs::read(format!("{name}.bin")).unwrap();
        let mut b=bytes.as_slice();
        let target=number(&mut b);
        let spec=(0..number(&mut b)).map(|_|number(&mut b) as u32).collect::<Vec<_>>();
        let expected=field(&mut b);
        let n=generate(&spec,target as u32,&mut dst).unwrap();
        assert_eq!(n,expected.len() as i64);
        assert_eq!(&dst[..n as usize],expected);
    }
    let bytes=std::fs::read("ui.bin").unwrap();
    let mut b=bytes.as_slice();
    let native=field(&mut b);
    let expected=field(&mut b);
    let n=ffi::scene_generate_native(native,false,&mut [0;256],&mut dst).unwrap();
    assert_eq!(n,expected.len() as i64);
    assert_eq!(&dst[..n as usize],expected);
    let bytes=std::fs::read("emit.bin").unwrap();
    let mut b=bytes.as_slice();
    let layout=field(&mut b);
    let expected=field(&mut b);
    let n=ffi::scene_emit_layout(layout,&[0;32],true,true,&mut [0;128],&mut [0;195],&mut dst,&mut [0;3]).unwrap();
    assert_eq!(n,expected.len() as i64);
    assert_eq!(&dst[..n as usize],expected);
    assert!(ffi::scene_layout(&[0,1],&[],&mut [0;6]).unwrap());
    assert_eq!(ffi::scene_grid_slot(&[0,99],&[0.,0.,0.,1.,0.,0.],99).unwrap(),1);
    assert!(ffi::scene_sparse_frame(&[],&[0.;3],false,0,&[0.;4],&mut [0.;4]).unwrap());
    assert_eq!(ffi::scene_sparse_update(&mut [],&mut [],&[],&[],&[],true,1.,&[],&[],&mut [],&mut [],&mut [],&mut [],&mut []).unwrap(),u32::MAX);
    assert_eq!(ffi::scene_input_count(true,0,0,8).unwrap(),9);
    assert_eq!(ffi::scene_stack(5).unwrap(),5);
    assert_eq!(ffi::scene_select_stack(&[1],&[],&[1],0,&mut [0;2],&mut [0]).unwrap(),2);
    assert_eq!(ffi::scene_positions(&[1],&mut [0;2]).unwrap(),1);
    assert_eq!(ffi::scene_present(&[],&[],0,false,false,0,7,&mut [0]).unwrap(),7);
    assert!(ffi::scene_snapshot_covered_entry_roots(&[],false,&mut [],&mut [],&mut []).unwrap());
    assert_eq!(ffi::scene_resolve(&[0;8],1,1,1).unwrap(),21);
    assert_eq!(ffi::scene_resolve_entries(&[0;8],&[],&[],1,1,1).unwrap(),21);
    assert_eq!(ffi::scene_inert(&[],&[],&[],0).unwrap(),25);
    assert_eq!(ffi::scene_apply(&[],&[],&[],&mut [],&mut []).unwrap(),25);
    assert_eq!(ffi::scene_refresh(&[0;8],&[0],&mut []).unwrap(),7);
    let rust=exact_scene::shadow::encode_bytes(&[Default::default()]).unwrap();
    let n=ffi::scene_encode_shadow(&[0;28],&mut dst).unwrap();
    assert_eq!(n,rust.len() as i64);
    assert_eq!(&dst[..n as usize],rust);
    assert_eq!(ffi::scene_collect_pairs(&[],&[],false,false,0,&mut [],&mut [],&mut []).unwrap(),-1);
    assert_eq!(ffi::scene_collect_from_revision(&[],&mut [],&mut [],&mut []).unwrap(),-1);
    assert_eq!(ffi::scene_native_trait(0,b"close").unwrap(),2);
    assert_eq!(ffi::scene_tier(1,0,0,true,false,0,0).unwrap(),1);
    assert_eq!(ffi::scene_raising(&[8,1],&mut [0]).unwrap(),1);
    assert_eq!(ffi::scene_vector_select(&[],&[],&mut []).unwrap(),-2);
    assert_eq!(ffi::scene_feature_tables(&[1],1,false,&mut [0]).unwrap(),1);
    assert_eq!(ffi::scene_measure_request(&[],&mut [0;2],&mut []).unwrap(),4);
    assert_eq!(ffi::scene_measure_complete(1,true,&[],&mut [1,1],&mut []).unwrap(),6);
    assert_eq!(ffi::scene_measure_rich(&[],&mut [0;2],&mut []).unwrap(),4);
}
