use web_output_k as k;

pub(crate) fn bytes(write: impl FnMut(&mut [u8])->Result<i64,k::LaserError>) -> Vec<u8> {
    with_space(256,write)
}
pub(crate) fn with_space(capacity:usize,mut write: impl FnMut(&mut [u8])->Result<i64,k::LaserError>) -> Vec<u8> {
    let limit=u32::MAX as usize;
    let mut buf=vec![0;capacity.clamp(1,limit)];
    loop {
        match write(&mut buf).unwrap() {
            -1 if buf.len()<limit=>buf.resize(buf.len().saturating_mul(2).min(limit),0),
            n=>{buf.truncate(usize::try_from(n).unwrap());return buf}
        }
    }
}
fn text(write: impl FnMut(&mut [u8])->Result<i64,k::LaserError>)->String {
    String::from_utf8(bytes(write)).unwrap()
}
pub(crate) fn pack<'a>(iter: impl IntoIterator<Item=&'a str>)->(Vec<u8>,Vec<u32>) {
    let mut data=Vec::new();
    let mut ends=Vec::new();
    for s in iter {
        data.extend_from_slice(s.as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    (data,ends)
}
fn role(plan:&crate::plan::Plan,site:usize)->Option<String>{
    crate::projection::props::literal(plan,site,exact_kernel_style::PropId::AccessibilityRole)
}
pub(crate) fn plan_has_tabpanel(plan: &crate::plan::Plan) -> bool {
    let roles:Vec<_>=(0..plan.nodes.len()).filter_map(|i|role(plan,i)).collect();
    let (data,ends)=pack(roles.iter().map(String::as_str));
    k::web_plan_has_tabpanel(&data,&ends).unwrap()
}
pub(crate) fn is_tabpanel(plan:&crate::plan::Plan,site:usize)->bool{
    k::web_is_tabpanel(role(plan,site).as_deref().unwrap_or("").as_bytes()).unwrap()
}
pub(crate) fn covering_css(tabs:bool)->&'static str{
    let value=bytes(|dst| k::web_covering_css(tabs,dst));
    if value==COVERING_CSS.as_bytes() { COVERING_CSS }
    else {assert_eq!(value,TABPANEL_COVERING_CSS.as_bytes());TABPANEL_COVERING_CSS}
}
pub(crate) fn covering_script_if(needed:bool,tabs:bool)->String {
    text(|dst|k::web_covering_script_if(needed,tabs,dst))
}
pub(crate) fn append_scheme(css:&mut String,scheme:&str){
    css.push_str(&text(|dst|k::web_append_scheme(scheme.as_bytes(),dst)));
}
pub(crate) fn document_sheet(css:&str)->String{
    text(|dst|k::web_document_sheet(css.as_bytes(),dst))
}
pub(crate) fn open_document(title:&str,lang:&str,page:&Page,styles:(&str,&str),viewport:&str,editable:bool)->String{
    let head=&page.head;
    let fields=[title,head.title.as_deref().unwrap_or(""),lang,head.description.as_deref().unwrap_or(""),
        styles.0,styles.1,viewport,&page.request_head.preconnect,&page.host_head,&page.root_mode,
        &page.html,&page.request_head.html];
    let (data,mut offsets)=pack(fields.into_iter().chain(page.hero_preloads.iter().map(|s|s.as_str())));
    offsets.insert(0,0);
    let flags=head.title.is_some() as u32|((head.description.is_some() as u32)<<1)|((editable as u32)<<2);
    let scripts=(page.shape_data.len()+page.activation.len()).try_into().unwrap();
    let document=text(|dst|k::web_open_document(&data,&offsets,flags,scripts,dst));
    // Independently check the actual emitted style against the original sink guard.
    // The upstream source lint mutates this guard and must detect the change.
    let css=crate::sanitize::escape_inline_style(styles.1);
    let editable=if editable { " data-exact-edit-sheet" } else { "" };
    const DOCUMENT_BASE_CSS:&str="body{margin:0;font:1rem system-ui,sans-serif}";
    let expected=format!("<style{editable}>{css}{DOCUMENT_BASE_CSS}</style>");
    assert!(document.contains(&expected),"K document lost the escaped style");
    document
}
pub(crate) fn folded(name:&str)->String{
    text(|dst|k::web_output_folded(name.as_bytes(),dst))
}
fn collisions(names:Vec<&str>,assets:usize,publishing:bool)->Result<(),Box<Diagnostic>>{
    let keys:Vec<_>=names.iter().map(|name|folded(name)).collect();
    let (data,ends)=pack(keys.iter().map(String::as_str));
    let mut pair=[0;2];
    let kind=k::web_check_document_assets(&data,&ends,assets.try_into().unwrap(),publishing,&mut pair).unwrap();
    if kind==0 {return Ok(())}
    let msg=text(|dst|k::web_output_conflict(kind,names[pair[0] as usize].as_bytes(),names[pair[1] as usize].as_bytes(),dst));
    Err(refusal(crate::diagnostic::INPUT,msg,match kind{
        1=>"Move the asset or choose a route with a different output path",
        2=>"Choose output paths that differ on a case-insensitive filesystem",
        _=>panic!("invalid conflict")
    }).into())
}
pub(crate) fn check_document_assets(documents:&[(String,String)],assets:&crate::assets::Cache)->Result<(),Box<Diagnostic>>{
    let keys=assets.iter().flat_map(|(name,fp)|[name.as_str(),fp.published_path.as_str()]);
    collisions(keys.chain(documents.iter().map(|(_,doc)|doc.as_str())).collect(),assets.len()*2,false)
}
