#[cfg(test)]
pub(super) fn oracle_flags(i:u8)->[u8;3]{
    let mut p=Packages::default();
    if i&1!=0{ p.providers.push(Provider{bindings:String::new(),module:"LocalOne".into(),directory:PathBuf::new(),sources:Vec::new()}); }
    if i&2!=0{ p.legacy.push("MapModule.swift".into()); }
    if i&4!=0{ p.legacy_root=Some("modules/apple".into()); }
    if i&8!=0{ p.bindings.push_str("map"); }
    [p.selected() as u8,p.local_views() as u8,p.can_reuse_host() as u8]
}
