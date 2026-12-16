fn advance(tick: &mut u32) {
    let next=gn::gn_advance_tick(*tick,true).unwrap();
    *tick=match u32::try_from(next) {
        Ok(value)=>value,
        Err(_)=>{
            // Reproduce the original overflow at the original call site
            // before changing the caller's state. Only unchecked builds
            // reach the wrapping result supplied by K.
            let _=*tick+1;
            u32::try_from(gn::gn_advance_tick(*tick,false).unwrap()).unwrap()
        }
    };
}
