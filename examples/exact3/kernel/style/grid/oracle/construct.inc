fn constructed() {
    for value in [0.,-0.,1.,-1.,f32::MAX,f32::INFINITY,f32::NEG_INFINITY,f32::NAN] {
        for t in [
            T::Points(value),T::Percent(value),T::Fr(value),T::FitContent(Fit::Points(value)),
            T::FitContent(Fit::Percent(value)),T::MinMax(Lo::Auto,Hi::Fr(value)),
            T::MinMax(Lo::Points(value), Hi::MaxContent), T::MinMax(Lo::MinContent,Hi::Percent(value)),
            T::MinMax(Lo::Percent(value),Hi::Points(1.)),T::MinMax(Lo::MaxContent,Hi::Auto),
        ]{
            let item=GridTracks::from_tracks(vec![t]);
            let raw=expected(&item).into_iter().flat_map(|(e,_)|e.to_le_bytes()).collect::<Vec<_>>();
            emit(8,&raw,item.css().as_bytes(),&[],&[item.storage_len() as u32,
                 item.is_finite() as u32,item.is_valid() as u32,item.reads_rem() as u32]);
        }
    }
    for count in [0,1,2,9999,10000,10001,usize::MAX] {
        let item=GridTracks::equal(count);
        let first=item.components().first().map(|_| &item.css()[..3]).unwrap_or_default();
        let payload=item.components().first().map(|c| match c{
            Comp::Single(T::Fr(x))=>x.to_bits(), _=>panic!(),
        }).unwrap_or(0);
        emit(9,&[],first.as_bytes(),&[],&[count.min(u32::MAX as usize) as u32,
             item.storage_len() as u32,payload,item.is_valid() as u32]);
    }
    let empty=GridTracks::from_tracks(vec![]);
    emit(8,&[],empty.css().as_bytes(),&[],&[0,empty.is_finite() as u32,empty.is_valid() as u32,0]);
}
fn row_cases(){
    use exact_kernel_style::generated::{StyleId as Id,StyleMask,StyleProps};
    use exact_kernel_style::style::{set_grid_dynamic,decode_grid_rows,encode_grid_rows,StyleValue};
    use exact_kernel_style::wire::codec::{Writer,Reader};
    let mut props=StyleProps::default();
    let ids=[Id::GridAutoFlow,Id::GridTemplateColumns,Id::GridTemplateRows,Id::GridColumn,Id::GridRow,Id::JustifyItems];
    for (id,text) in ids.into_iter().zip(["dense column","[c] 2fr","3px","4 / 6","span 5","unsafe right"]){
        set_grid_dynamic(&mut props,id,&StyleValue::Text(text.into())).unwrap();
    }
    let encode=|p:&StyleProps,m| {
        let mut w=Writer::new();
        encode_grid_rows(p,m,&mut w);
        w.into_vec()
    };
    let mut parts=vec![];
    for id in ids {
        let b=encode(&props,StyleMask::of(id));
        parts.push(b.len() as u8);
        parts.extend(b);
    }
    for subset in 0..64u32{
        let mut mask=StyleMask::default();
        for (i,id) in ids.iter().enumerate(){ if subset & (1<<i)!=0{ mask.set(*id); } }
        let raw=encode(&props,mask);
        let mut other=StyleProps::default();
        let mut reader=Reader::new(&raw);
        decode_grid_rows(&mut other,mask,&mut reader).unwrap();
        assert_eq!(reader.position(),raw.len());
        assert_eq!(encode(&other,mask),raw);
        for end in 0..raw.len(){
            let mut short=Reader::new(&raw[..end]);
            let failure=decode_grid_rows(&mut other,mask,&mut short).unwrap_err();
            assert!(matches!(failure,exact_kernel_style::error::DecodeError::Truncated{..}));
        }
        emit(10,&parts,&raw,&[],&[subset]);
    }
    for id in [ids[0],ids[5]]{
        for v in [0,1,4,5,29,30,255]{
            let data=[v];
            let mut r=Reader::new(&data);
            let ok=decode_grid_rows(&mut props,StyleMask::of(id),&mut r).is_ok();
            assert_eq!(r.position(),1);
            emit(11,&[],&[],&[],&[id as u32,v as u32,ok as u32]);
        }
    }
}
