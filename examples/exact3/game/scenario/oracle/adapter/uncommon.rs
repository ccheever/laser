// Exercise the actual long-window reader with short loans, and both
// refusal formatters without inducing allocator failure in the engine.
fn uncommon(){
    let d=Drive{arguments:vec![1,2,3],seed:7,identity:Identity::default(),inputs:vec![],
                pins:vec![DrivePin{tick:Tick(4),input_cursor:0}]};
    let encoded=data::encode(&d);
    for n in 0..=encoded.len(){
        let bytes=&encoded[..n];
        assert_eq!(decode_drive(bytes),read_drive(bytes,true));
        assert_eq!(read_drive(bytes,true),data::decode::<Drive>(bytes).map_err(|e|e.to_string()));
    }
    for e in ["","outside","拒否"]{
        assert_eq!(sc_sweep_message(8,0,e,""),format!("sweep snapshot open refused: {e}"));
        assert_eq!(sc_sweep_message(9,0,e,""),format!("fork refused: {e}"));
        for (op,msg) in [(5,format!("shrink fork refused: {e}")),(6,format!("shrink input refused: {e}"))]{
            assert_eq!(sc_shrink_message(op,e),msg);
        }
    }
}
