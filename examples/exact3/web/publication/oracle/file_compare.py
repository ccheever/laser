"""Rust-only reference helpers and unmodified private Rust expressions."""
from pathlib import Path
import json, os, subprocess
import file_bridge


def run(work,src):
    # Cargo's own artifact names include the exact serde and diagnostic
    # types used by the pinned Provenance derive. No target layout assumed.
    command=['cargo','build','--locked','--offline','--manifest-path',src.parents[1]/'Cargo.toml',
             '-p','exact-static-web','--message-format=json']
    rows=subprocess.check_output(command,text=True)
    libs={}
    for row in map(json.loads,rows.splitlines()):
        for f in row.get('filenames',[]):
            if f.endswith('.rlib'):
                libs[row['target']['name']]=f
    args=(work/'rust.args').read_text()
    for name in ('serde','exact_diag'):
        args+='--extern\n'+name+'='+libs[name]+'\n'
    (work/'file.args').write_text(args)

    def function(module,name):
        source=(src/(module+'.rs')).read_text()
        start=source.index('pub(crate) fn '+name+'(')
        return source[start:source.index('\n}',start)+2]+'\n'

    o=(src/'output.rs').read_text()
    p=(src/'provenance.rs').read_text()
    tabs=function('tab_keys','emit')
    for file in ('tab-key-input.js','tab-keys.js'):
        tabs=tabs.replace('"'+file+'"',json.dumps(str(src/file),ensure_ascii=False))
    ref=file_bridge.imports()+'''
use exact_static_web::sanitize;
use exact_diag::Range;
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,BTreeSet};
use publication_map::Files;
mod publication { include!(env!("BINDINGS")); }
mod projection {
    #[derive(Default)]
    pub struct Head {
        pub title: Option<String>, pub description: Option<String>,
        pub html: String, pub preconnect: String,
    }
    #[derive(Default)]
    pub struct Page {
        pub html: String, pub head: Head, pub request_head: Head, pub root_mode: String,
        pub activation: String, pub shape_data: String, pub hero_preloads: Vec<String>, pub host_head: String,
    }
'''+function('projection','escape')+'}\n'
    ref+='mod window_mode {\n'+function('window_mode','attribute')+'}\n'
    ref+='mod resource {\n'+function('resource','quote')+'}\n'
    ref+='mod tab_keys {\n'+tabs+'}\n'
    ref+='mod output {\nuse crate::projection::{escape,Page};\n'
    ref+='\n'.join(line for line in o.splitlines() if 'const DOCUMENT_' in line)+'\n'
    ref+=function('output','open_document')+'}\n'
    ref+=p[p.index('#[derive'):p.index('pub fn why')]
    generated=work/'file_compare.rs'
    generated.write_text(ref+Path('oracle/file_compare.rs').read_text())
    exe=work/'file_compare'
    subprocess.run(['rustc','--edition=2021','-O','-Awarnings',generated,'@'+str(work/'file.args'),
                    '-L',work,'-lstatic=publication','-o',exe],check=True)
    return int(subprocess.check_output([exe],text=True))
