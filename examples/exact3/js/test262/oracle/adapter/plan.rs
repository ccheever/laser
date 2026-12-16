    let raw=meta.flag("raw");
    let mask=crate::ffi::t262_plan(profile.sloppy,profile.can_block,meta.flag("CanBlockIsTrue"),
        meta.flag("CanBlockIsFalse"),raw,raw && meta::opens_strict(source),meta.flag("module"),
        meta.flag("onlyStrict"),meta.flag("noStrict")).unwrap();
    if mask>=16 {return Err(State::Unsupported(context(mask,"","")));}
    let mut schedule=[0;4];
    let len=crate::ffi::t262_schedule(mask,&mut schedule).unwrap();
    let sloppy_dropped=schedule[3]!=0;
    let kinds=schedule[..len as usize].iter().map(|&tag|match tag{
        1=>Kind::Script{strict:false},2=>Kind::Script{strict:true},4=>Kind::Module,_=>unreachable!()
    });
