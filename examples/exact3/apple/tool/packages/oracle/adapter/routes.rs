use super::{bridge::{self,ffi},local::Packages};
use std::collections::{BTreeMap,BTreeSet};

fn mapper(paths:&BTreeMap<String,String>, callbacks:&BTreeSet<String>, separate:bool)->String{
    let s=bridge::routes(paths,callbacks);
    bridge::text(|dst| ffi::at_packages_route_source(separate.into(),&s,dst))
}

impl Packages {
    pub fn url_schemes(&self)->Vec<String>{
        let s=bridge::routes(&self.routes,&self.callbacks);
        bridge::strings(&bridge::validated(|dst| ffi::at_packages_url_schemes(&s,dst)))
    }

    pub(super) fn route_source(&self,mac:bool,registration:Option<&mut String>)->Option<String>{
        let s=bridge::routes(&self.routes,&self.callbacks);
        let source=|m| bridge::text(|dst| ffi::at_packages_route_source(m,&s,dst));
        let host=if let Some(library)=registration {
            library.push_str(&source(6+mac as u8));
            source(4+mac as u8)
        } else { source(2+mac as u8) };
        (!host.is_empty()).then_some(host)
    }
}
