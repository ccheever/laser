#[allow(unused_imports)]
pub(crate) mod k {
    include!("mac.rs");
}

pub(crate) fn executable(name: &str) -> String {
    let mut result = vec![0; name.len().max(8)];
    let size = k::mac_executable(name.as_bytes(), &mut result).expect("mac_executable trapped");
    let n = usize::try_from(size).unwrap();
    assert!(n <= result.len());
    result.truncate(n);
    String::from_utf8(result).unwrap()
}

use crate::select::SelectedPlan;

pub(crate) fn render(f: impl Fn(&mut [u8]) -> Result<u64, k::LaserError>) -> String {
    let n = usize::try_from(f(&mut []).unwrap()).unwrap();
    let mut data = vec![0; n];
    assert_eq!(f(&mut data).unwrap(), n as u64);
    String::from_utf8(data).unwrap()
}

fn pack(names: &[String]) -> Vec<u8> {
    let mut data = Vec::new();
    for name in names {
        data.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        data.extend(name.as_bytes());
    }
    data
}

pub(crate) fn validate_launch(names: &[String]) -> Result<(), String> {
    if k::mac_launch_valid(&pack(names)).unwrap() {
        Ok(())
    } else {
        Err("launch must list distinct module names matching [a-z][a-z0-9]*".into())
    }
}

include!("flags.rs");

pub fn emit_links(s: &SelectedPlan) -> (String, String) {
    emit_with_updates(s, false, s.archive_plan.ibex_carrier)
}

pub(crate) fn emit_with_updates(s: &SelectedPlan, delivery: bool, ibex: bool) -> (String, String) {
    let bits = flags(s);
    let names = pack(&s.launch);
    let sources = pack(&s.archive_plan.mac_store_sources);
    let part = |header| render(|buf| k::mac_links(header, &bits, &s.worker_font_weights,
        &names, &sources, delivery, ibex, buf));
    (part(true), part(false))
}

use crate::MacosAppConfig;
include!("meta.rs");

pub(crate) fn render_plist(c: &MacosAppConfig, fonts: bool, menus: &str) -> Result<String,String> {
    c.validate()?;
    let fields=plist_fields(c,menus);
    let schemes=pack(&c.url_schemes);
    Ok(render(|dst| k::mac_plist(&fields,&schemes,&dimensions(c),c.accessory,
        c.explicit_otp_autofill,fonts,c.window.keep_running,dst)))
}

pub(crate) fn entitlement(purposes:&std::collections::BTreeMap<String,String>) -> String {
    let keys=pack(&purposes.keys().cloned().collect::<Vec<_>>());
    render(|dst| k::mac_entitlements(&keys,dst))
}

pub(crate) fn bundle_id(slug:&str) -> String {
    render(|dst| k::mac_bundle_id(slug.as_bytes(),dst))
}

pub(crate) fn workspace(panes:usize,dividers:usize,ids:Vec<String>) -> Result<(),String> {
    match k::mac_workspace(panes.try_into().unwrap(),dividers.try_into().unwrap(),&pack(&ids)).unwrap(){
        0=>Ok(()),
        1=>Err("host.macos.workspace needs two or more panes with one divider between adjacent panes".into()),
        _=>Err("host.macos.workspace must reference distinct, nonempty testId values".into())
    }
}

pub(crate) fn window(w:&crate::WindowConfig) -> Result<(),String> {
    let values=[w.width,w.height,w.min_width,w.min_height];
    let [a,b,c,d]=values.map(f64::to_bits);
    match k::mac_window(a,b,c,d).unwrap() {
        0=>Ok(()),
        5=>Err(format!("host.macos.window minWidth/minHeight ({}x{}) cannot exceed width/height ({}x{}); fix app.json",w.min_width,w.min_height,w.width,w.height)),
        i=>{
            let name=["width","height","minWidth","minHeight"][i as usize-1];
            Err(format!("host.macos.window.{name} must be finite and positive, got {}; fix app.json",values[i as usize-1]))
        }
    }
}

pub(crate) fn config(c:&MacosAppConfig)->Result<(),String> {
    match k::mac_identity(c.name.as_bytes(),c.bundle_id.as_bytes()).unwrap() {
        1=>return Err("app name must be nonempty; set `name` in app.json".into()),
        2=>return Err(format!("invalid CFBundleIdentifier `{}`; use ASCII letters, digits, `.`, `-`, or `_`",c.bundle_id)),
        _=>{}
    }
    validate_launch(&c.launch)?;
    if !k::mac_store(c.store,&pack(&c.store_sources)).unwrap(){
        return Err("host.macos.storeSources requires store=true and distinct, nonempty names".into())
    }
    if let Some(w)=&c.workspace {w.validate()?;}
    window(&c.window)
}

pub(crate) fn sha(data:&[u8])->String {
    render(|dst| k::mac_sha256(data,dst))
}

pub(crate) fn swift_job(work:&std::path::Path,release:bool,help:&str)->Vec<String>{
    let cache=exact_apple_tool::swift_module_cache(work).join("cas");
    let cache=cache.display().to_string();
    let path=work.display().to_string();
    render(|dst|k::mac_swift_job(help.as_bytes(),path.as_bytes(),cache.as_bytes(),release,dst))
        .split('\0').map(String::from).collect()
}

pub fn format_refusal_guidance(raw:&str)->(Option<String>,Option<String>){
    let bytes=render(|dst|k::mac_guidance(raw.as_bytes(),dst));
    match bytes.split_once('\0') {
        None=>(None,None),
        Some((a,b))=>(Some(a.to_owned()),Some(b.to_owned()))
    }
}

pub(crate) fn providers(origin:bool,swift:bool,has_ts:bool,file:bool,c:&MacosAppConfig,sources:&mut Vec<String>)->Result<u32,String>{
    let mut retained=vec![0;sources.len()];
    let result=k::mac_providers(origin,swift,has_ts,c.store,file,&pack(sources),&pack(&c.store_sources),&mut retained).unwrap();
    match result as u32 {
        0=>Ok(0),
        tag @ (1|2)=>{
            let mut flags=retained.into_iter();
            sources.retain(|_|flags.next()==Some(1));
            Ok(tag)
        }
        3=>Err("macOS Origin collections cannot run app-owned Swift calls yet".into()),
        4=>Err("macOS Origin collections cannot run an app.ts or store.rs worker. Use an ordinary plan for app calls.".into()),
        5=>Err("host.macos.store requires store.rs and a declared app source.".into()),
        6=>Err("List the calls handled by store.rs in host.macos.storeSources when app.ts is present.".into()),
        7=>Err(format!("host.macos.storeSources contains an unknown or repeated source: {}",c.store_sources[(result>>32) as usize])),
        8=>Err("host.macos.storeSources must leave at least one source for app.ts. Omit the list for a store-only app.".into()),
        _=>panic!("invalid provider packet")
    }
}

pub(crate) fn index(s:&str)->Result<[u32;22],String> {
    let mut slots=[0;22];
    let mut tape=vec![0;s.len()];
    match k::mac_manifest(s.as_bytes(),&mut tape,&mut slots).unwrap(){
        0=>Ok(slots),
        2=>Err(serde_json::from_str::<serde_json::Value>(s).unwrap_err().to_string()),
        _=>panic!("short manifest index")
    }
}

pub(crate) fn value_at(s:&str,at:u32)->Option<serde_json::Value> {
    let text=&s[at as usize..];
    if text.is_empty(){return None}
    Some(serde_json::Deserializer::from_str(text).into_iter().next().unwrap().unwrap())
}

pub(crate) fn image_pixels()->String{
    render(k::mac_image_pixels)
}
