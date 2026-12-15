"""Compile private helpers and fixtures verbatim alongside the ABI adapters."""
import re, os
from pathlib import Path

def function(src,name):
    return re.search(r'(?ms)^(?:pub(?:\([^)]+\))? )?fn '+name+r'\b.*?^}',src).group()+'\n'

def prepare(src,work):
    def read(name): return (src/(name+'.rs')).read_text()
    def funcs(file,names): return ''.join(function(read(file),n) for n in names.split())
    v,t,h=map(read,['verify','tool','hybrid_verify'])
    shared='''#![allow(dead_code,unused_imports)]
use std::{collections::HashSet,path::PathBuf};
include!(env!("AT_BIND"));
type Result<T>=std::result::Result<T,String>;
const ASSET:&str="assets/delivery.json";
#[derive(Debug,Default,Copy,Clone,PartialEq,Eq)]
'''+t[t.index('pub struct Sizes'):t.index('pub fn preflight')]+t[t.index('#[derive(Clone, Copy, Debug)]'):t.index('impl Product')]+t[t.index('const PAGE'):t.index('pub type')]+v[v.index("pub(crate) struct Entry"):v.index('// The SDK pipeline')]+h[h.index('#[derive(Clone, Debug, Default)]'):h.index('/// Verified byte')]+h[h.index('const BUNDLED_ASSET_PREFIX'):h.index('/// Maximum size')]
    ref=funcs('verify','measure directory directory_in_range signature entry elf half wide word')
    ref+=funcs('hybrid_verify','normalize_package dex_entry_index valid_bundled_asset_rel is_bundled_image_asset is_bundled_video_asset is_bundled_font_asset parse_verify_hybrid_args')
    ref+=funcs('game','shader_bundle asset_bundle signer')
    fixtures=funcs('tests','elf archive archive_with_entries archive_with_descriptor zip')+funcs('game_tests','bundle')
    adapters=''.join((Path('oracle/adapter')/(name+'.rs')).read_text() for name in ['verify','game','hybrid_verify'])
    s=shared+'\nmod fixtures {use super::*;\n'+fixtures+'''\n}
mod adapted {use super::*;
'''+adapters+'\n}\n'+ref+Path('oracle/parts.rs').read_text()
    # Expose private items only to their parent test driver.
    s=s.replace('\nfn ', '\npub(crate) fn ')
    (work/'parts.rs').write_text(s)

def replay(literal):
    for i,line in enumerate(Path('oracle/parts.vec').read_text().splitlines()):
        tag,raw,answer=line.split(' ',2)
        data=literal(bytes.fromhex(raw))
        yield 'pub fn test_part_%d() -> bool:\n\tlet s=%s\n\t%s\n'%(i,data,answer.replace('|','\n\t'))
