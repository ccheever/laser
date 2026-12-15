"""Compile private helpers and fixtures verbatim alongside the ABI adapters."""
import re, os
from pathlib import Path

def function(src,name):
    return re.search(r'(?ms)^(?:pub(?:\([^)]+\))? )?fn '+name+r'\b.*?^}',src).group()+'\n'

def prepare(src,work):
    def read(name): return (src/(name+'.rs')).read_text()
    def funcs(file,names): return ''.join(function(read(file),n) for n in names.split())
    os.environ['AT_ACTIVITY']=str(src/'activity.rs')
    os.environ["AT_GRADLE"]=str(src/"native_views/gradle.rs")
    v,t,h=map(read,['verify','tool','hybrid_verify'])
    shared='''#![allow(dead_code,unused_imports)]
use std::{collections::HashSet,path::PathBuf};
include!(env!("AT_BIND"));
type Result<T>=std::result::Result<T,String>;
const ASSET:&str="assets/delivery.json";
#[derive(Debug,Default,Copy,Clone,PartialEq,Eq,serde::Deserialize)]
#[serde(deny_unknown_fields)]
'''+t[t.index('pub struct Sizes'):t.index('pub fn preflight')]+t[t.index('#[derive(Clone, Copy, Debug)]'):t.index('impl Product')]+t[t.index('const PAGE'):t.index('pub type')]+v[v.index("pub(crate) struct Entry"):v.index('// The SDK pipeline')]+h[h.index('#[derive(Clone, Debug, Default)]'):h.index('/// Verified byte')]+h[h.index('const BUNDLED_ASSET_PREFIX'):h.index('/// Maximum size')]
    shared+=re.search(r'(?m)^const HYBRID_VECTORS: .*?;$',h).group()+'\n'
    ref=funcs('verify','measure directory directory_in_range signature entry elf half wide word')
    ref+=funcs('hybrid_verify','validate_vectors_bin normalize_package dex_entry_index valid_bundled_asset_rel is_bundled_image_asset is_bundled_video_asset is_bundled_font_asset parse_verify_hybrid_args')
    ref+=funcs('game','shader_bundle asset_bundle signer collect_dex_classes')
    ref+='use exact_android_tool::{world_stem,WorldSpec};\n'+funcs('world_table','parse_worlds_value')
    ref+=funcs('verify','attribute launchable no_driver exports native_extraction')
    ref+=funcs('hybrid_verify','no_wgsl_payload check_dynamic_colour_symbols parse_nm_symbol_line no_naga_symbols')
    ref+=v[v.index("const DELIVERY_EXPORTS"):v.index("/// `delivery` admits")]
    for name in ['HYBRID_LIB','SURFACE_LIB','DYNAMIC_PALETTE_SYMBOL']:
        ref+=re.search(r'(?m)^const '+name+r': .*?;$',h).group()+'\n'
    ref+='fn signature_scheme(signature:&str)->bool{'+'signature.lines()'+v.split('if !signature.lines()')[1].split('}) {')[0]+'})}\n'
    os.environ["AT_VERIFY"]=str(src/"verify.rs")
    os.environ["AT_HYBRID"]=str(src/"hybrid_verify.rs")
    fixtures=funcs('tests','elf archive archive_with_entries archive_with_descriptor zip badging manifest_tree')+funcs('game_tests','bundle dex')
    adapters=''.join((Path('oracle/adapter')/(name+'.rs')).read_text() for name in ['verify','game','hybrid_verify','policy'])
    s=shared+'\nmod fixtures {use super::*;\n'+fixtures+'''\n}
mod adapted {use super::*;
'''+'// BEGIN ADAPTER\n'+adapters+'\n// END ADAPTER\n}\n'+ref+Path('oracle/parts.rs').read_text()+Path('oracle/dex.rs').read_text()+Path('oracle/inspect.rs').read_text()+Path('oracle/worlds.rs').read_text()+Path('oracle/generated.rs').read_text()+Path('oracle/zip.rs').read_text()+Path('oracle/texts.rs').read_text()
    # Expose private items only to their parent test driver.
    s=s.replace('\nfn ', '\npub(crate) fn ')
    (work/'parts.rs').write_text(s+host_refs(read,funcs)+selection(read)+game_module(read,funcs)+rows(read,src))

def replay(literal):
    for i,line in enumerate(Path('oracle/parts.vec').read_text().splitlines()):
        tag,raw,answer=line.split(' ',2)
        data=literal(bytes.fromhex(raw))
        yield 'pub fn test_part_%d() -> bool:\n\tlet s=%s\n\t%s\n'%(i,data,answer.replace('|','\n\t'))

def host_refs(read,funcs):
    a=read('activity')
    src=a[a.index('    let package = product.package();'):a.index('    assemble_android_manifest')]
    src+=a[a.index('    let (label, body)'):a.index('    io(')]
    xml=a.split('stage.join("res/values/strings.xml"),')[1].split('),\n        ),')[0].strip()+')'
    v=read('native_views/resources')
    rule=v[v.index('if item.name != "resources.arsc"'):v.index('            return Err(format!("unsupported Android APK resource')]
    return ('mod hosts { use super::emit; type Result<T> = std::result::Result<T, String>;\n'
        +funcs('native_views','bound release_class')+funcs('native_views/protocol','literal')
        +funcs('native_views/resources','digest')+funcs('delivery_fixture','hex')+funcs('build','hello_link_args')
        +''.join(re.search(r'(?m)^.*const '+name+r': .*?;$',read(file)).group()+'\n' for file,name in [('sdk','RUST_TARGET'),('build','DEVICE_RECIPE'),('native_views','RELEASE_CLASS'),('tool','MIN_SDK')])
        +'const TARGET_SDK:u32=36;\nfn templates(product:exact_android_tool::Product)->(String,String,&\'static str){\n'
        +src+'(base,activity,label)\n}\nfn resource_permitted(name:&str)->bool { struct Item<\'a>{name:&\'a str} let item=Item{name};'
        +rule+'return false;} true }\n'+'fn xml_for(label:&str)->String{'+xml+'}\n'+Path('oracle/activity.rs').read_text()+Path('oracle/gradle.rs').read_text()+Path('oracle/control_cases.rs').read_text()+Path('oracle/host.rs').read_text().replace('fn host_cases()', 'pub fn host_cases()')+'\n}\n')

def selection(read):
    sdk=read('sdk')
    g=read('native_views/gradle')
    m=read('main')
    lib=read('native_views/libraries')
    jdk=sdk[sdk.index('                release\n'):sdk.index('\n            })',sdk.index('                release\n'))]
    std=sdk[sdk.index('            name.as_encoded_bytes().starts_with'):sdk.index('                && file.path()')]
    gradle=g[g.index('    for required in ['):g.index('    let init =')]
    pin=lib[lib.index('struct Pin {'):lib.index('#[derive(Deserialize)]',lib.index('struct Pin {'))]
    merge=lib[lib.index('    fn merge('):lib.index('    /// Keep XML')]
    arms=re.findall(r'(?m)^        (\[command[^\n]+?) => \{',m)
    assert arms
    cli='#[allow(unused_variables)] fn command(args:&[std::ffi::OsString])->u32 {match args{'+''.join(arm+'=>'+str(i)+',' for i,arm in enumerate(arms,1))+'_=>0}}\n'
    product=m[m.index('match product.to_str()'):m.index('                _ => return Err')]
    return ('''mod selectors {use super::{emit, Result, ffi, Product};
use std::{ffi::OsStr, path::Path, collections::BTreeMap};
pub(super) fn jdk(release:&str)->bool {'''+jdk+'}\npub(super) fn stdlib(name:&OsStr)->bool{'+std+
        '}\nfn gradle(root:&Path)->Result<()>{'+gradle+'Ok(())}\n'+pin+
        '#[derive(Default)] struct Libraries{pins:BTreeMap<String,Pin>}\nimpl Libraries{'+merge+
        '}\nfn product(product:&OsStr)->Option<Product>{Some('+product+'_=>return None})}\n'+
        cli+Path('oracle/select.rs').read_text()+'}\n')

def game_module(read,funcs):
    g=read('game')
    fixture=read('game_tests')
    defs=g[g.index('#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]'):g.index('/// The game package')]+g[g.index("type Measured"):g.index("fn measure")]
    consts=fixture[fixture.index('const LIBRARY'):fixture.index('/// Where the manifest')]+g[g.index('const SHADERS'):g.index(';\n',g.index('const SHADERS'))+2]
    return ('mod game_ref { use super::*; use fixtures::{zip,elf as fixture_elf,bundle,dex};\n'+defs+consts+
        funcs('game','defines defines_checked measure')+'mod packages {use super::*;use fixtures::elf;\n'+funcs('game_tests','package stored_package').replace('fn ','pub(super) fn ')+'}\n'+
        'mod mixed {use super::*;use crate::adapted::{elf_result,dex_reason};\n// BEGIN ADAPTER\n'+Path('oracle/adapter/game_measure.rs').read_text().replace("fn measure","pub(super) fn measure")+"\n// END ADAPTER\n}\n"+
        Path("oracle/game_cases.rs").read_text()+'}\n')

def rows(read,src):
    t=read('tool')
    ledger=read('ledger').replace('use crate::{Product, Result, Sizes};','use super::{Product, Result, Sizes,emit,ffi};')
    delivery=read('delivery').replace('use crate::{Product, Result};','use super::{Product, Result};')
    os.environ['AT_LEDGER']=str(src.parent.parent/'ledger.toml')
    return ('impl Sizes {'+t.split('impl Sizes {')[1]+'\nmod original_delivery {\n'+delivery+'}\nmod fixture {\n'+read('delivery_fixture')+
        '}\nmod rows {\n'+ledger+Path('oracle/rows.rs').read_text()+'}\n')
