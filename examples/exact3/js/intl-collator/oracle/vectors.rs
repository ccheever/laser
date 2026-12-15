use exact_js_intl_collator::*;
fn main(){
    println!("\n@export_abi\npub fn test_jc_magic() -> bool:\n\tfacets no_gc, fuel");
    let mut blobs=vec![b"NOT_ICU".to_vec(),vec![],b"EXICU02\0".to_vec(), b"EXICU02\0\0\0".to_vec()];
    for i in 0..8 {
        let mut b=b"EXICU02\0\0\0".to_vec();
        b[i]^=1;blobs.push(b);
    }
    for b in blobs{
        let error=CollatorCatalogue::from_postcard(&b).err();
        let valid=error.as_deref()!=Some("invalid icu.postcard magic header");
        let text:String=b.iter().map(|c|format!("\\x{c:02x}")).collect();
        println!("\tif jc_header(b\"{text}\")!={valid}: return false");
    }
    println!("\treturn true");
}
