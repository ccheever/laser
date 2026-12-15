    let app=item.extension().is_some_and(|v|v=="app");
    let mut upload=item.to_owned();
    let mut response=Vec::new();
    let mut previous=0;
    let mut result=Ok(());
    loop{
        previous=crate::adapter::k::mac_ticket(previous,app,result.is_ok()).unwrap();
        result=match previous{
            0=>return result,
            1=>{
                upload.set_extension("zip");
                checked(Command::new("/usr/bin/ditto").args(["-c","-k","--keepParent"]).arg(item).arg(&upload),
                    "prepare app for notarization").map(drop)
            }
            2=>checked(Command::new("/usr/bin/xcrun").args(["notarytool","submit"]).arg(&upload)
                .args(["--keychain-profile",profile,"--wait","--timeout","30m","--output-format","json"]),
                "submit for notarization").map(|output|response=output.stdout),
            3=>accepted(&response),
            4|5=>checked(Command::new("/usr/bin/xcrun").args(["stapler",if previous==4{"staple"}else{"validate"}]).arg(item),
                "apply and validate notarization ticket").map(drop),
            6=>verify(item),
            7=>return Ok(()),
            _=>panic!("invalid notary operation")
        }
    }
