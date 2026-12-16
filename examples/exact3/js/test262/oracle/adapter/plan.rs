    let raw=meta.flag("raw");
    let mask=crate::ffi::t262_plan(profile.sloppy,profile.can_block,meta.flag("CanBlockIsTrue"),
        meta.flag("CanBlockIsFalse"),raw,raw && meta::opens_strict(source),meta.flag("module"),
        meta.flag("onlyStrict"),meta.flag("noStrict")).unwrap();
    match mask {
        16=>return Err(State::Unsupported("sloppy mode".into())),
        32=>return Err(State::Unsupported("CanBlockIsFalse".into())),
        64=>return Err(State::Unsupported("CanBlockIsTrue".into())),
        _=>{}
    }
    let kinds=[Kind::Script{strict:false},Kind::Script{strict:true},Kind::Module]
        .into_iter().enumerate().filter_map(|(i,k)| (mask & (1<<i)!=0).then_some(k));
    let sloppy_dropped=mask & 8!=0;
