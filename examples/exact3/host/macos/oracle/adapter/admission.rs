    let mut config=None::<MacosAppConfig>;
    let mut refusals=Vec::new();
    let mut has_motion_refusal=false;
    let mut previous=0;
    let mut result=Ok(());
    loop{
        previous=crate::adapter::k::mac_admit(previous,result.is_err(),is_origin,check_links,!refusals.is_empty()).unwrap();
        let cfg=||config.as_ref().unwrap();
        result=match previous {
            1=>MacosAppConfig::load(app_dir).map(|c|config=Some(c)),
            2=>cfg().validate_workspace(plan),
            3=>crate::resources::plan(app_dir).map(drop),
            4=>crate::launch::sources(app_dir,&cfg().launch).map(drop),
            5=>crate::reader::documents(plan,app_dir,is_origin).map(drop),
            6=>exact_apple_tool::build::native_views::local::macos(plan,app_dir).map(drop),
            7=>crate::calls::compile(plan,app_dir,cfg(),is_origin,false).map(drop),
            8=>{(refusals,has_motion_refusal)=presentation_refusals(plan);Ok(())},
            9=>{refusals.extend(check_clipboard(plan,app_dir,is_origin).err());Ok(())},
            10=>{
                let config=cfg();
                LINK_BODY
                Ok(())
            }
            11=>return Err(vec![MacosAdmissionRefusal{
                sites:BTreeSet::new(),key:None,message:result.unwrap_err(),guidance:None
            }]),
            12=>return Err(refusals),
            13=>return Ok(()),
            _=>panic!("invalid admission action")
        };
    }
