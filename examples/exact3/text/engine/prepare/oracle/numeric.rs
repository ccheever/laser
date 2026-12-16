fn te_float_cases() -> usize {
    let specials = [-0.0,0.0,f64::NEG_INFINITY,f64::INFINITY,f64::NAN,f64::from_bits(1)];
    let mut checked=0;
    for v in specials {
        for i in 0..8 {
            let mut x=[1.25,2.,3.,4.,5.,6.,7.,8.];
            x[i]=std::hint::black_box(v);
            let expected=te_measure(x,true,true,true);
            let mut row=x;
            assert!(engine_k::te_measure_cell(&mut row,true,true,true).unwrap());
            assert_eq!([row[0],row[5],row[6],row[7]].map(f64::to_bits),expected.map(f64::to_bits),"cell {i} {v:?}");
            let mut scan=engine_k::TePrepareScan{prefix:x[5],edges:x[6],removed:x[7],..Default::default()};
            let input=engine_k::TePrepareMeasure{advance:x[0],left:x[1],right:x[2],letter:x[3],word:x[4],cp:32,text:1,..Default::default()};
            let mut dst=[engine_k::TePrepareOutput::default()];
            assert!(engine_k::te_prepare_forward(&mut scan,&[input],&mut dst,true).unwrap());
            assert_eq!([scan.prefix,scan.edges,scan.removed].map(f64::to_bits),expected.map(f64::to_bits)[1..],"forward {i} {v:?}");
            checked+=1;
        }
        for (space,size) in [(v,2.),(2.,v)] {
            let (interval,minimum)=te_tab(space,None,size);
            let stop=engine_k::te_prepare_tab(space,size,false).unwrap();
            assert_eq!([stop.interval_bits,stop.minimum_bits],[interval,minimum].map(f64::to_bits));
            checked+=1;
        }
        let mut pen=engine_k::TePrepareProjection::default();
        let mut advances=[-0.0];
        let expected=advances[0]+std::hint::black_box(v);
        assert!(engine_k::te_prepare_glyph(&mut pen,b"a",&mut advances,0,v).unwrap());
        assert_eq!(advances[0].to_bits(),expected.to_bits());
        checked+=1;
    }
    checked
}
