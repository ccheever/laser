
// The site writer returns the width bits, modal ownership and literal
// flag together. Forward that one response to the policy writer.
fn history_site_flags(plan:&Plan,i:usize)->[u32;3]{
    use crate::{history_input::Input,history_ffi::ffi};
    let row=Input::split_site(plan,i).bytes(ffi::web_split_site,"split_site");
    let width=u64::from_le_bytes(row[6..].try_into().unwrap());
    [(width!=0) as u32,row[3] as u32,row[2] as u32]
}
