pub(super) struct Controlled<'a> {
    wc_view:&'a [Node]
}
pub(super) fn controlled<'a>(checked:&'a Checked<'_>)->Controlled<'a>{
    Controlled{wc_view:&checked.expanded.root.view}
}
pub(super) fn applied(written:&str)->Option<&'static str>{
    let r=super::wc::applied(written);
    if r==0 {return None}
    let lo=(r>>32) as usize;
    Some(&super::wc::ARIA[lo..lo+(r as u32 as usize)])
}
