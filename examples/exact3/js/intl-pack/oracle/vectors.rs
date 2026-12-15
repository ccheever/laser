use exact_js_intl_pack::*;
fn main(){
    println!("\n@export_abi\npub fn test_jp_languages() -> bool:\n\tfacets no_gc, fuel");
    for name in ["en-US","abc","en","zh-Hant","en_US","und","","x","a23","123","abcd","not a locale!!!"] {
        let locales=[name];
        let coll=pack_collator(Some(&locales));
        let base=pack_base(&PackFilter{locales:Some(&locales),calendars:None});
        assert_eq!(base.as_ref().err(),coll.as_ref().err());
        if let Err(msg)=&base {
            assert_eq!(msg,&format!("invalid app.json locale `{name}`: The given language subtag is invalid"));
        }
        println!("\tif jp_language(b{name:?})!={}: return false",base.is_ok());
    }
    println!("\treturn true");
}
