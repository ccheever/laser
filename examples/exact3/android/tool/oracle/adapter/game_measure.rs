fn measure(bytes: &[u8]) -> Result<Measured<'_>> {
    let mut scratch = vec![0; bytes.len()];
    let mut slots = vec![0; bytes.len() / 16 + 1];
    let mut sizes = [0; 11];
    let mut detail = [0; 8];
    let status =
        crate::ffi::at_game(bytes, &mut scratch, &mut slots, &mut sizes, &mut detail).unwrap();
    let [apk, library, dex, resources, drift, grey, signature, zip_overhead, lib, a, b] = sizes;
    let slice = |offset: u64, n: u64| &bytes[offset as usize..(offset + n) as usize];
    let data = || slice(detail[0].into(), detail[1].into());
    let name = || std::str::from_utf8(data()).unwrap();
    Err(match status{
        0=>return Ok((GameSizes{apk,library,dex,resources,shaders:[drift,grey],signature,zip_overhead},slice(lib,library),[slice(a,drift),slice(b,grey)])),
        1=>"game APK ZIP directory is malformed; rebuild the game APK".into(),
        2=>"game APK signature block is missing or malformed; sign it with apksigner".into(),
        3=>format!("duplicate game APK entry {}",name()),
        4=>format!("unexpected game APK entry {}; rebuild the game APK",name()),
        5=>format!("{} must be stored; pack it with zip -0",name()),
        6=>{
            let reason=match detail[2] {
                28=>String::new(),
                code=>format!(" ({})",dex_reason(code,data(),detail[3..].try_into().unwrap()))
            };
            format!("classes.dex is not a DEX file that defines {ACTIVITY}{reason}; compile the shell's Activity into it")
        }
        7=>format!("{LIBRARY}: {}",elf_result(detail[2]).unwrap_err()),
        8=>format!("{} is not a baked Vulkan bundle (a shader key table, then a Vulkan manifest); rebake it",name()),
        9=>{
            let missing=["","AndroidManifest.xml","resources.arsc","classes.dex",LIBRARY,SHADERS[0],SHADERS[1]][detail[0]as usize];
            format!("the game APK has no {missing}; rebuild the game APK")
        }
        _=>unreachable!(),
    })
}
