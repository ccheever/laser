pub fn audit(){
    println!("{} {:?}",round(4095,4096),add_row("[a]\nn=1","a","b","[b]\nn=2").unwrap());
    let product=crate::product("sample");
    let result=record_device_product("hello","sample",&product).map_err(String::from);
    println!("{result:?} {}",fs::read_to_string("apple/ledger.toml").unwrap());
}
