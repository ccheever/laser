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
        # Use the same logical lengths even on filesystems that cannot
        # represent a 2^50 byte file. Keep both dir_bytes bodies verbatim.
        fs=(src/'src/fs_confined.rs').read_text()
        kfs=(adapter/'fs_confined.rs').read_text()
        out.write("""
mod sparse {
    type Sizes=Vec<(String,u64)>;
    type Path=[u64];
    type StampError=();
    fn collect_sizes(_: &Path, sizes: &Path, files: &mut Sizes) -> Result<(),StampError> {
        files.extend(sizes.iter().enumerate().rev().map(|(i,&n)|(i.to_string(),n)));
        Ok(())
    }
    mod original {
        use super::*;
""" + fs[fs.index('pub fn dir_bytes('):fs.index('fn collect_sizes(')] + """
    }
    mod adapted {
        use super::*;
        fn walk(sizes: &Path, _: Option<&Path>, _: bool) -> Result<Sizes,StampError> {
            let mut files=vec![];
            collect_sizes(sizes,sizes,&mut files)?;
            Ok(files)
        }
""" + kfs[kfs.index('fn ordered_with<'):kfs.index('pub(crate) fn sorted_entries(')] + kfs[kfs.index('pub fn dir_bytes('):] + """
    }
    pub fn check() {
        for (count,total) in [(16383,u64::MAX-(1<<50)+1),(16384,0),(16385,1<<50)] {
            let sizes=vec![1<<50; count];
            let reference=original::dir_bytes(&sizes).unwrap();
            assert_eq!(reference.0,total);
            assert_eq!(adapted::dir_bytes(&sizes).unwrap(),reference);
        }
    }
}
""")
    os.environ['AST_READERS']=str(path)
