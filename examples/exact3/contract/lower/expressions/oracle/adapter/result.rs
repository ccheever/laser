    let first=match given.first() {
        Some(Ty::List(_)|Ty::BoundedList(..))=>1,
        Some(Ty::Enum(_))=>2,
        Some(Ty::String)=>3,
        _=>0,
    };
    let track=l.types.shapes.tracks_list_maxima();
    Ok(match cl_ffi::cl_expr_call_result(family,u32::try_from(given.len()).expect("projection exceeds u32"),first,track).unwrap(){
        1=>match &given[0]{Ty::List(t)|Ty::BoundedList(t,_)=>Ty::Option(t.clone()),_=>unreachable!()},
        mode @ (2|3)=>concat_type(&given[0],&given[1],mode==2),
        4=>Ty::String,
        5=>given[0].clone(),
        6=>given[0].flattened().unwrap_or(Ty::Unknown),
        7=>Ty::Unknown,
        8=>Ty::from_roster(f.returns()),
        _=>panic!("invalid call result")
    })
}
