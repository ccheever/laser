net = "serve_js/net_rt.rs"
src = "serve_js.rs"
helpers = "serve_js/helpers.rs"
rust = """
use std::{sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}}, collections::{HashSet,HashMap}, net::SocketAddr};
mod rt {
use super::*;
""" + part(net,"pub(super) struct SecurityPolicy", "pub(super) enum WsOutbound") + """
}
use rt::*;
mod helper {
use super::*;
""" + part(helpers,"pub(super) fn extract_authority_from_origin") + """
}
use helper::*;
struct Request {ws_key: Option<()>, pending_upgrade: Option<()>, server_id: u64, remote_addr: String}
struct Server {budget: Arc<AtomicUsize>,max_buffered_bytes:usize}
struct Context {pending_reqs:HashMap<u64,Request>,servers:HashMap<u64,Server>}
fn upgrade(ctx:&Context,req_id:u64)->Result<(),String>{
""" + part(src,"            let req = ctx\n                .pending_reqs\n                .get(&req_id)\n                .ok_or_else(|| \"request is no longer pending", "            let latest_slot =") + """
    Ok(())
}
#[derive(Copy, Clone)]
struct JsValue(bool);
impl JsValue {const UNDEFINED: Self=Self(false);fn is_object(self)->bool{self.0}}
fn make_err(_:(),s:&str)->String{s.to_string()}
fn serve(vm:(),staging:bool,args:&[JsValue])->Result<(),String>{
""" + part(src,"        if staging {\n            return Err(make_err(", "        let r_opts = vm.push_root(opts);") + """
    Ok(())
}
"""
generated=True
faults=[
    ("start=8","start=7"), ("if kind==1:", "if kind==0:"),
    ("amount>limit-base","amount>=limit-base"),("let notify=s[2]==0","let notify=s[2]!=0"),
    ("if (flags&4)!=0:", "if (flags&4)==0:"),
]
