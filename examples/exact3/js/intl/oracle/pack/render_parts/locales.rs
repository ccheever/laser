// Locale tag parsing and canonical keys. Included by render.rs.
fn locales() {
    use icu_locale_core::Locale;
    start("locales");
    println!("\tvar key: FixedArray[u8, 1024]=fixed_new()");
    let mut long = String::from("en");
    for n in (0..70).rev() {
        long.push_str(&format!("-aaaa{n:03}"));
    }
    for tag in [
        long.as_str(),
        "en-0-abc-p-def",
        "en-1-abc-q-def",
        "en-9-abc-y-def",
        "en-p-abc-0-def",
        "eQ-Od-6-qo-v-VWGS-4-Rp-t-wZf-u-sU1",
        "en-t-en-1996-1996",
        "ui-fIBE-1996-2o0W-t-en-1996-1996-p4-zNnm-x-c",
        "ba-",
        "LbA-fonipa-9jGE-fonipa-d-8-MPn-x-BdV",
        "UmB-ZvJG-1996-fonipa-1996-l-xUbixUFq-1-Xxao-q-WOE-Y",
        "DP-AThz-bNCh5-56xs-4-Kf-t-Pa-u-ytU-nu-S1e7fz-P0-nu-m4umJx-Wb-d0",
        "zzb-.-_B /.",
        "en-abcdefgh",
        "en-abcdefghi",
        "en-abcde-ABCDE",
        "en-t-EN-abcde-ABCDE-h0-hello",
        "en-u-ab-true-foo",
        "en-u-nu-arab-nu-latn",
        "en-u-nu-true",
        "en-u-abc-abc-kf-upper",
        "en-t-en-abcde-1996",
        "en-u-aa-!",
        "en-t-en-abcde-abcde-!",
        "en-p-tt-P-ab",
        "en-0-abc-0-def",
        "en-8-abc-x-def",
        "en-4-abc-t-de",
        "en-5-abc-u-nu-latn",
        "en-6-abc-v-wxyz",
        "en-a-abcdefghi",
        "en-x-abcdefghi",
        "en-US",
        "AZ-ZZ",
        "en-t-a9-foo",
        "en-t-a9-xy",
        "en-t-en-Latn-US-fonipa",
        "en-t-en-CA-US",
        "en-t-en-abcde",
        "en-t-en-XX-CA",
        "en-t-en-333",
        "en-abcde-abcde",
        "en-u",
        "en-u-x",
        "en-t-abcde",
        "en-a-zz-a-yy",
        "en-u-ca-ca",
        "en-u-nu",
        "en-u-nu-true",
        "en-Latn-us",
        "en-u-12",
        "en-1901-abcde",
        "en-001-1901",
        "en-US-abcde-1901",
        "en_US",
        "zh-cmn",
        "en-x",
        "en-u-a0",
        "root",
        "en-t-de",
        "en-t-de-u-hc-h23",
        "en-x-0",
        "fr-u-nu-arab-hc-h23-ca-gregory",
        "en-u-foo-bar-nu-arab",
        "en-u-nu-arab-nu-latn",
        "en-US-t-en-h0-hybrid",
        "en-x-1",
    ] {
        let input = lit(tag.as_bytes());
        match tag.parse::<Locale>() {
            Ok(mut loc)=>{
                loc.extensions.private.clear();
                loc.extensions.transform.clear();
                loc.extensions.other.clear();
                let printed=loc.to_string();
                let packed=(u64::from(u32::try_from(loc.id.to_string().len()).unwrap()))|((u64::from(u32::try_from(printed.len()).unwrap()))<<32);
                println!("\tif intl_locale(tag: {input}, all_unicode: true, edit key: key.as_mut_slice())!={packed}: return false");
                println!("\tif true:\n\t\tif not key.as_slice().eq_at(0, {}): return false",lit(printed.as_bytes()));
            }
            Err(e)=>{
                let errors = ["The given language subtag is invalid", "Invalid subtag", "Invalid extension", "Duplicated extension"];
                let id=errors.iter().position(|s| *s==e.to_string()).unwrap()+1;
                println!("\tif intl_parse(tag: {input}, all_unicode: true, edit key: key.as_mut_slice())!={id}: return false");
                println!("\tif intl_locale(tag: {input}, all_unicode: true, edit key: key.as_mut_slice())!=0: return false");
            }
        }
    }
    println!("\treturn true");
}
