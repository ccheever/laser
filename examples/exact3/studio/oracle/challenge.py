"""Perturb the actual K return, before the adapter consumes it.

Each entry has an early-return control too. On the second control the
binding must execute and the changed value must reach the Rust client.
Restoring the stock answer after the call must defeat that control.
"""
from pathlib import Path
import re

WINDOWS = {'digest','compare','message'}
BOARD = {
    'digest': ('hash_text','out_ret','dst[0] = if dst[0]==48 {49} else {48};'),
    'compare': ('compare_window','out_ret == 0','out_ret = -1;'),
    'message': ('piece','out_ret >> 32 == 1','out_ret += 1_u64 << 32;'),
    'new': ('new', 'out_ret', 'b[6] ^= 1;'),
    'call': ('call', 'out_ret == 10', 'b[16] ^= 1;'),
    'drop': ('call', 'out_ret == 37', 'b[0] = 39; out_ret = 39;'),
    'worker': ('worker', 'out_ret == 1 && s[11] != 0', 's[11] = 19;'),
    'revision': ('digest', 'out_ret', 'dst[0] = if dst[0]==48 {49} else {48};'),
    'text': ('text', 'reason == 1 && out_ret > 0', 'dst[0] = 33;'),
    'refuse': ('code', 'out_ret == 1', 'out_ret = 2;'),
    'verdict': ('verdict', 'out_ret > 0', 'dst[0] = 33;'),
}
HTTP = {
    'parse_content_length': ('length', 'true', 'out_ret = 42;'),
    'strip_http_crlf': ('line', 'true', 'out_ret = 0;'),
    'trim_http_ows': ('ows', '!s.is_empty()', 'out_ret = 0;'),
    'is_header_token': ('token', 'true', 'out_ret = !out_ret;'),
    'is_safe_segment': ('segment', 'true', 'out_ret = !out_ret;'),
    'allowed_host': ('endpoint', '!origin', 'out_ret = !out_ret;'),
    'allowed_origin': ('endpoint', 'origin', 'out_ret = !out_ret;'),
    'reason': ('reason', 'out_ret > 0', 'dst[0] = 33;'),
    'decode': ('decode', 'out_ret > 0', 'out_ret = 0;'),
}

def instrument(body, entries, probes, abi):
    assert set(entries)==set(probes)
    binding=(abi/'studio.rs').read_text()
    for entry in entries:
        fn,guard,action=probes[entry]
        pattern=r'(?ms)^pub fn studio_'+fn+r'\(.*?^}'
        block=re.search(pattern,binding)[0]
        assert block.count('Ok(out_ret)')==1
        injection=f'if ({guard}) && super::alter("{entry}") {{ {action} }}\n    '
        binding=binding.replace(block,block.replace('Ok(out_ret)',injection+'Ok(out_ret)'))
    helper="""
fn alter(entry: &str) -> bool {
    use std::sync::{Once, OnceLock};
    static TARGET: OnceLock<String> = OnceLock::new();
    static LOG: Once = Once::new();
    if TARGET.get_or_init(|| std::env::var("STUDIO_ALTER").unwrap_or_default()) != entry {
        return false;
    }
    LOG.call_once(|| std::fs::write(std::env::var_os("STUDIO_HIT").unwrap(),entry).unwrap());
    true
}
"""
    marker='include!(concat!(env!("K_ABI"), "/studio.rs"));'
    assert body.count(marker)==1
    return body.replace(marker,helper+binding)
