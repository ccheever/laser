// Independent optimized Rust baseline. Host owns storage; no allocation here.
use std::slice::{from_raw_parts, from_raw_parts_mut};
#[no_mangle]
pub unsafe extern "C" fn rust_carry(dp:*const u64,nd:u32,up:*const u64,nu:u32,ip:*mut u64,ni:u32,ap:*mut u64,na:u32)->u64 {
 if nd!=nu||nd!=ni||nd!=na||nd%4!=0{return 0}
 let d=from_raw_parts(dp,nd as usize);let u=from_raw_parts(up,nu as usize);
 let incoming=from_raw_parts_mut(ip,ni as usize);let after=from_raw_parts_mut(ap,na as usize);
 let mut c=[0u64;4];
 for row in (0..nd as usize).step_by(4).rev(){for lane in 0..4{let m=c[lane]&!d[row+lane];after[row+lane]=m;c[lane]=m|u[row+lane];incoming[row+lane]=c[lane];}}
 1
}
#[no_mangle]
pub unsafe extern "C" fn rust_unfold(dp:*mut u64,n:u32)->u64 {
 let d=from_raw_parts_mut(dp,n as usize);
 for i in 1..d.len(){if d[i]==0{return 0}d[i]^=d[i-1];}1
}
#[no_mangle]
pub unsafe extern "C" fn rust_solve(gp:*const u32,ng:u32,ep:*const u32,ne:u32,dp:*const u64,nd:u32,up:*const u64,nu:u32,ip:*mut u64,ni:u32,ap:*mut u64,na:u32,limit:u64)->u64 {
 if limit==u64::MAX||ng%4!=0||ng!=nd||ng!=nu||ng!=ni||ng!=na{return u64::MAX}
 let g=from_raw_parts(gp,ng as usize);let e=from_raw_parts(ep,ne as usize);
 let d=from_raw_parts(dp,nd as usize);let u=from_raw_parts(up,nu as usize);
 let incoming=from_raw_parts_mut(ip,ni as usize);let after=from_raw_parts_mut(ap,na as usize);
 let mut endpoint=0usize;
 for r in (0..g.len()).step_by(4){
  if incoming[r..r+4].iter().any(|&x|x!=0)||after[r..r+4].iter().any(|&x|x!=0){return u64::MAX}
  for k in 0..2{let t=g[r+k];if t!=u32::MAX&&(t%4!=0||t>=ng){return u64::MAX}}
  let stop=g[r+3] as usize;
  if g[r+2] as usize!=endpoint||stop<endpoint||stop>e.len()||stop%2!=0{return u64::MAX}
  for k in (endpoint..stop).step_by(2){if e[k]%4!=0||e[k]>=ng{return u64::MAX}}
  endpoint=stop;
 }
 if endpoint!=e.len(){return u64::MAX}
 for pass in 1..=limit{
  let mut changed=false;
  for r in (0..g.len()).step_by(4).rev(){
   let mut row=[0u64;4];
   for k in 0..2{if g[r+k]!=u32::MAX{let t=g[r+k] as usize;for l in 0..4{row[l]|=incoming[t+l];}}}
   for l in 0..4{row[l]&=!d[r+l];}
   for k in (g[r+2] as usize..g[r+3] as usize).step_by(2){let t=e[k] as usize;let reg=e[k+1];
    for l in 0..4{let mut v=incoming[t+l];if reg<256&&reg/64==l as u32{v&=!(1u64<<(reg%64));}row[l]|=v;}}
   for l in 0..4{let v=row[l]|u[r+l];changed|=row[l]!=after[r+l]||v!=incoming[r+l];after[r+l]=row[l];incoming[r+l]=v;}
  }
  if !changed{return pass}
 }0
}
