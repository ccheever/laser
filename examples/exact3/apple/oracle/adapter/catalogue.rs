// The original declaration ordinals and export names are constants.
#[path="abi/apple.rs"] #[allow(dead_code,unused_imports)] mod k;
fn main() {
    let mut name=[0;32];
    for index in 0.. {
        let len=k::apple_link_name(index,&mut name).unwrap() as usize;
        if len==0 { break }
        let symbol=std::str::from_utf8(&name[..len]).unwrap();
        if !k::apple_link_presenter(index).unwrap() { print!("#[cfg(test)] "); }
        let always = match symbol { "lists" | "list_seek" => "any()", _ => "all()" };
        println!("selector!({symbol}, {index}, {always});");
    }
}
