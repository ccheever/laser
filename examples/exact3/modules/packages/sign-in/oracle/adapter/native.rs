use crate::kernel::*;







use crate::{
    authorize_request, verify_assertion_nonce, AppleCredentialState, SignInAssertion, SignInError,
    SignInProvider, PACKAGE_ID,
};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry};
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use exact_module_schema::Target;
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet};

pub trait SignInEdge: Send {
    fn present_apple(
        &mut self,
        client_id: &str,
        hashed_nonce: &str,
    ) -> Result<SignInAssertion, SignInError>;
    fn apple_credential_state(&self, user_id: &str) -> AppleCredentialState;
    fn present_google(
        &mut self,
        client_id: &str,
        hashed_nonce: &str,
    ) -> Result<SignInAssertion, SignInError>;
    fn revoke_user(&mut self, user_id: &str);
    fn destroy(&mut self);
    fn is_destroyed(&self) -> bool;
}

#[derive(Default)]
pub struct UnboundSignInEdge {
    destroyed: bool,
}

fn label(code:u32)->String{
 let mut buf=[0;96];let n=si_label(code,&mut buf).unwrap();
 String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
impl SignInEdge for UnboundSignInEdge{
 fn present_apple(&mut self,_:&str,_:&str)->Result<SignInAssertion,SignInError>{Err(SignInError::Unavailable(label(7)))}
 fn present_google(&mut self,_:&str,_:&str)->Result<SignInAssertion,SignInError>{Err(SignInError::Unavailable(label(8)))}
 fn apple_credential_state(&self,_:&str)->AppleCredentialState{AppleCredentialState::NotFound}
 fn revoke_user(&mut self,_:&str){}
 fn destroy(&mut self){self.destroyed=true}
 fn is_destroyed(&self)->bool{self.destroyed}
}
pub struct SignInNativeHost<E:SignInEdge>{
 edge:E,clients:[String;2],grants:Vec<u8>,users:Vec<u8>
}
impl<E:SignInEdge> SignInNativeHost<E>{
 pub fn new(edge:E,a:impl Into<String>,g:impl Into<String>,grants:BTreeSet<String>)->Self{
 Self{edge,clients:[a.into(),g.into()],grants:crate::frames(&grants),users:vec![]}
 }
 pub fn is_destroyed(&self)->bool{self.edge.is_destroyed()}
 fn update(&mut self,op:u32,user:&str){
 let mut dst=vec![0;self.users.len()+user.len()+4];let n=si_revocations(op,&self.users,user.as_bytes(),&mut dst).unwrap();
 assert!(n as usize<=dst.len());dst.truncate(n as usize);self.users=dst
 }
 pub fn revoke_credential(&mut self,user:&str){self.update(1,user);self.edge.revoke_user(user)}
 pub fn sign_in_with_apple(&mut self,d:&mut ModuleDoor,c:&mut HostCoordinatorRegistry,owner:u64,activation:bool,foreground:bool,raw:&str)->Result<Json,DoorError>{self.call(d,c,owner,activation,foreground,raw,0)}
 pub fn sign_in_with_google(&mut self,d:&mut ModuleDoor,c:&mut HostCoordinatorRegistry,owner:u64,activation:bool,foreground:bool,raw:&str)->Result<Json,DoorError>{self.call(d,c,owner,activation,foreground,raw,1)}
 pub fn get_apple_credential_state(&mut self,d:&mut ModuleDoor,c:&mut HostCoordinatorRegistry,owner:u64,user:&str)->Result<Json,DoorError>{self.call(d,c,owner,false,true,user,2)}
 fn call(&mut self,d:&mut ModuleDoor,c:&mut HostCoordinatorRegistry,owner:u64,active:bool,fg:bool,arg:&str,op:u32)->Result<Json,DoorError>{
 let key=if op==2{"userId"}else{"nonce"};
 let origin=if active{CallOrigin::UserGesture}else{CallOrigin::App};
 let (ctx,a)=d.admit_call(c,PACKAGE_ID,&label(18+op),&BTreeMap::from([(key.into(),json!(arg))]),owner,origin,active,fg,false,None,None)?;
 let id=ctx.request_id;
 let action=si_dispatch(op,matches!(a,Admission::Queued(_)),&self.users,arg.as_bytes()).unwrap();
 let value=match action{
 5|6=>{d.cancel_call(c,id);return Err(DoorError::Busy{resource:label(action)})},
 3=>json!(label(1)),
 2=>json!(label(self.edge.apple_credential_state(arg)as u32)),
 _=>self.present(action,d.target,arg).map_err(|err|{
 let tag=match err{SignInError::ClientIdGrantDenied{..}=>10,SignInError::NonceMismatch=>11,SignInError::InvalidNonce=>12,SignInError::Unavailable(_)=>13,SignInError::UnsupportedOnTarget(_)=>14};
 let code=label(tag);let _=d.deliver_reply(c,id,&Err(code.clone()));DoorError::Custom{code,message:format!("{err:?}")}
 })?
 };
 d.deliver_reply(c,id,&Ok(value.clone()))?;Ok(value)
 }
 fn present(&mut self,action:u32,target:Target,arg:&str)->Result<Json,SignInError>{
 let provider=[SignInProvider::Apple,SignInProvider::Google][action as usize];
 let client=&self.clients[action as usize];
 let digest=crate::auth(provider,target,client,arg,&self.grants)?;
 let a=match provider{SignInProvider::Apple=>self.edge.present_apple(client,&digest),SignInProvider::Google=>self.edge.present_google(client,&digest)}?;
 verify_assertion_nonce(arg,&a)?;
 self.update(2,&a.user_id);
 let [token,user]=[a.identity_token,a.user_id].map(|v|serde_json::to_vec(&v).unwrap());
 let mut dst=vec![0;128+token.len()+user.len()];
 let n=si_assertion(a.provider as u32,&token,&user,&mut dst).unwrap();
 Ok(serde_json::from_slice(&dst[..n as usize]).unwrap())
 }
 pub fn destroy(&mut self,d:&mut ModuleDoor,c:&mut HostCoordinatorRegistry){self.update(3,"");self.edge.destroy();d.destroy(c);}
 pub fn run_canonical_scenario(&mut self,d:&mut ModuleDoor,c:&mut HostCoordinatorRegistry)->Result<(Json,Json,Json),DoorError>{
 let a=self.sign_in_with_apple(d,c,1,true,true,&label(15))?;
 let s=self.get_apple_credential_state(d,c,1,a["userId"].as_str().unwrap_or(&label(17)))?;
 let g=self.sign_in_with_google(d,c,1,true,true,&label(16))?;
 self.destroy(d,c);Ok((a,s,g))
 }
}
