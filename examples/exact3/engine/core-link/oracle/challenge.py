"""Instrument only the scratch FFI. Change one completed reply per probe."""
import re

# Every replacement must remain decodable by the adapter. An ignored reply
# leaves the observed result unchanged, even if other K calls still run.
changes = {
    'dictionary':'let other:&[u8]=if &dst[..out_ret as usize]==b"text_align" {b"wrap_flow"}else{b"text_align"}; dst[..other.len()].copy_from_slice(other);out_ret=other.len() as u32;',
    'easing':'out_ret=u32::MAX;',
    'padding_step':'out_ret=3;',
    'layout_link':'let other:&[u8]=if &dst[..out_ret as usize]==b"None" {b"Some(exact_core_layout::driver_block_without_inline)"}else{b"None"};dst[..other.len()].copy_from_slice(other);out_ret=other.len() as u32;',
    'fetch_link':'dst[0]=88; out_ret=1;',
    'target':'out_ret ^= 128 | 32 | 64; if out_ret & 3 == 3 { out_ret ^= 1; }',
    'development':'out_ret ^= 1;',
    'nodes':'out_ret ^= 3;',
    'surface':'out_ret ^= 3;',
    'queries':'out_ret = (out_ret ^ 1023) & !3072 | (u32::from(out_ret & 3072 == 0)<<10);',
    'plan_needs_tier2_text':'out_ret ^= 1;',
    'decode_layers':'''out_ret ^= 15;
        if !ids.is_empty() { out_ret = (out_ret & 15) | (u64::from(out_ret>>32 == 0)<<32); }''',
    'refresh':'if sites.len() >= 3 { out_ret = u32::from(out_ret==0); }',
    'press':'if !ids.is_empty() { out_ret = u32::from(out_ret==0); }',
    'emit_profile':'out_ret ^= 8 | 4;',
    'app_manifest':'out_ret = u64::from(out_ret==0);',
    'value_grant':'out_ret = u32::from(out_ret==0);',
    'clipboard_link':'out_ret = u32::from(out_ret==0);',
    'body_links':'dst[0]=88; out_ret=1;',
    'box_lower':'out_ret = if out_ret==0 {3} else {0};',
    'grid_step':'if matches!(out_ret,0|2|3){out_ret=4;}',
    'grid_placement':'out_ret=u64::MAX;',
    'tracks':'out_ret=u32::MAX;',
    'combine':'out_ret=0;',
    'blur':'out_ret=u64::MAX;',
    'axis':'out_ret ^= 1;',
    'dimension_store':'out_ret=0;',
    'lower_dimension':'out_ret=u64::MAX;',
    'eval_font_ops':'dst[0]=0;',
    'masks':'out_ret ^= 1;',
    'step':'state[5]=71; out_ret=9;',
}
for key in ('promotions_skipping','plan_tier2_text_promotions'):
    changes[key]='''if sites.len()>=3 {
        if out_ret==0 { sites[..3].copy_from_slice(&[0,87,204]); out_ret=3; }
        else {out_ret=0;}
    }'''
for key in ('format_op','terminal_module','emit_collection',
            'serialize_custom_font_stacks','data','message'):
    changes[key]='dst[0]=88; out_ret=1;'

def instrument(code):
    # Single-threaded probes. The hot path when disarmed is an atomic load.
    prelude = """
use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
pub static CALLS: AtomicUsize=AtomicUsize::new(0);
static TARGET: AtomicUsize=AtomicUsize::new(0);
static MATCHED: AtomicUsize=AtomicUsize::new(0);
fn hit(id:usize)->bool {
    CALLS.fetch_add(1,Relaxed);
    if TARGET.load(Relaxed)!=id { return false; }
    MATCHED.fetch_add(1,Relaxed);
    true
}
pub fn finish()->bool {
    TARGET.store(0,Relaxed);
    MATCHED.swap(0,Relaxed)>0
}
pub fn arm(name:&str) {
    TARGET.store(match name {
"""
    arms=[]
    def patch(m):
        name=m[1]
        action='out_ret = !out_ret;' if m[2]=='bool' else changes.get(name)
        if not action: return m[0]+'\n    crate::CALLS.fetch_add(1,crate::Relaxed);'
        index=len(arms)+1
        arms.append(f'"{name}"=>{index},')
        return m[0]+f'\n    if crate::hit({index}) {{ {action} }}'
    pattern=r'(?m)^pub fn cl_(\w+)\(.*?\) -> Result<(\w+), LaserError> \{\n(?:    .*\n)*?    LaserError::from_status\(st\)\?;'
    body,n=re.subn(pattern,patch,code)
    assert n==code.count('pub fn cl_') and n>0
    return prelude+'\n'.join(arms)+'_=>panic!("unknown ABI {name}")},Relaxed);\n}\n'+body
