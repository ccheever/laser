from pathlib import Path
import os

def sources(work):
    src=Path(os.environ['RUST_TREE'])/'apple/stamp'
    build=(src/'build.rs').read_text()
    classify=(src/'src/classify.rs').read_text()
    plist=(src/'src/plist.rs').read_text()
    adapter=(work/'overlay/apple/stamp/src').resolve()
    modified=(adapter/'classify.rs').read_text()
    # Slice only at function boundaries. No expression substitutions.
    common="""
use std::collections::{BTreeMap,BTreeSet};
use serde_json::Value;
use crate::rust;
"""
    original=common+"""
use exact_apple_stamp::{host_manifest::HostTemplate,classify::NativeReason,manifest_impact::{self,ManifestImpact}};
"""+classify[classify.index('fn push('):classify.index('#[derive',classify.index('fn push('))]+classify[classify.index('fn classify_manifest('):classify.index('fn scan_dir(')]+plist[plist.index('fn apple_category('):]+build[build.index('fn read_impacts('):]+Path('oracle/readers.rs').read_text()
    current="use std::collections::BTreeMap; use adapted::{classify::NativeReason,host_manifest::HostTemplate};\n"+modified[modified.index('fn push('):modified.index('#[derive',modified.index('fn push('))]+modified[modified.index('fn classify_manifest('):modified.index('fn scan_dir(')]+'pub fn reasons'+Path('oracle/readers.rs').read_text().split('pub fn reasons')[1]
    path=work/'readers.rs'
    path.write_text("mod original {\n"+original+"\n}\nmod current {\n"+current+"\n}\n")
    with path.open('a') as out:
        out.write('mod original_build {\n'+build+'\npub fn run() { main() }\n}\n')
    os.environ['AST_READERS']=str(path)
