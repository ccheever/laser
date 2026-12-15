// Cross-check the immutable StyleId table with the pinned kernel.
use exact_kernel_style::{StyleId,StyleProps};
fn main(){
    let defaults=StyleProps::default();
    let mut data=Vec::new();
    for id in StyleId::ALL {
        let mut value=String::new();
        exact_kernel_style::row_json::row_json(id,defaults.get(id),&mut value);
        data.push(u8::try_from(id.name().len()).unwrap());
        data.push(u8::try_from(value.len()).unwrap());
        data.push(u8::from(id.inherited()));
        data.extend(id.name().as_bytes());
        data.extend(value.as_bytes());
    }
    let ids=[StyleId::Transition,StyleId::Animation,StyleId::ClipPath,StyleId::Filter,
        StyleId::Rotate,StyleId::BackdropFilter,StyleId::LocalInsetTop,StyleId::LocalInsetRight,
        StyleId::LocalInsetBottom,StyleId::LocalInsetLeft,StyleId::BackgroundImage];
    println!("{}",StyleId::ALL.len());
    for id in ids {print!("{} ",id as u32);}
    println!();
    for b in data {
        if (32..=126).contains(&b) && ![34,92].contains(&b) {print!("{}",b as char);}
        else {print!("\\x{b:02x}");}
    }
    println!();
}
