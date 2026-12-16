"""Observe the original Entry::recipe_directory on the shared recipe batch."""
import json
import os
from pathlib import Path
import tempfile

import shared_checks as shared


def inputs():
    rows=[r["argv"] for r in map(json.loads,(shared.root/"catalogue/oracle/vectors.jsonl").read_bytes().splitlines()) if "argv" in r]
    rows+=[["--target-dir",name] for name in (
        "", ".", "..", "./", "/", "//", ".//.", "a/../", "a//b/./.", "x.", ".x", "...",
        "a/..//é/", "a/b//", "a/../c", " ./ ", "dir\\leaf", "a///./child/.//.",
        "one/two/../.", "三/界", "a/./b/./c...", "a/\0b")]
    rows.extend([[],["--target-dir"],["--","--target-dir","path","--target-dir","other"]])
    return rows


def harvest(rows):
    rust=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    entry=rust[rust.index("struct Entry {"):rust.index("struct Catalogue {")]
    start=rust.index("fn flag<'a>(")
    flag=rust[start:rust.index("\n}",start)+2]
    program="""#![allow(dead_code)]
use std::path::{Path, PathBuf};
type Result<T>=std::result::Result<T,String>;
"""+entry+flag+"""
fn observe(args:Vec<String>) {
    let entry=Entry {args, archive:PathBuf::new(),key:String::new()};
    match entry.recipe_directory() {
        Ok(name)=>{
            let bytes=name.as_encoded_bytes();
            let mut offset=0;
            for (i,arg) in entry.args.iter().enumerate(){
                let begin=arg.as_ptr() as usize;
                let ptr=bytes.as_ptr() as usize;
                if ptr>=begin && ptr+bytes.len()<=begin+arg.len(){
                    println!("{}\\t{}\\t{}",i,offset+(ptr-begin),bytes.len());
                    return
                }
                offset+=arg.len();
            }
            panic!("result did not borrow an argument");
        }
        Err(e) if e=="archive recipe lacks its directory"=>println!("4294967295\\t0\\t0"),
        Err(e) if e=="archive recipe lacks its name"=>{
            // Empty strings can share the same address. Retain the original flag position.
            let i=entry.args.windows(2).position(|pair| pair[0]=="--target-dir").unwrap()+1;
            let offset:usize=entry.args[..i].iter().map(String::len).sum();
            println!("{}\\t{}\\t0",i,offset);
        }
        Err(e)=>panic!("{}",e),
    }
}
fn main(){
"""
    for args in rows:
        parts=["String::from_utf8(vec!["+','.join(map(str,a.encode()))+"]).unwrap()" for a in args]
        program+="observe(vec!["+','.join(parts)+"]);\n"
    shared.work_root.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory(dir=shared.work_root) as tmp:
        folder=Path(tmp)
        (folder/"original.rs").write_text(program+"}\n")
        shared.run(folder,["rustc","--edition=2021","original.rs","-o","original"])
        return shared.run(folder,["./original"])


def program(rows,answers):
    text=['from "types.lsrk" import AtSpan',
          'from "recipe_rows.lsrk" import AtRecipeRange, at_recipe_append',
          'from "entry.lsrk" import AtCatalogueEntry, AtRecipeDirectory, at_entry_append, at_entry_directory']
    for i,(args,answer) in enumerate(zip(rows,answers)):
        data=bytearray()
        ends=[0]
        for arg in args:
            data.extend(arg.encode())
            ends.append(len(data))
        literal='b"'+''.join(f'\\x{x:02x}' for x in data)+'"'
        arg,offset,size=map(int,answer.split("\t"))
        text+=['', '@export_abi', f'pub fn test_at_entry_vector_{i}() -> bool:', '\tfacets fuel',
               '\tvar entries: Arena[AtCatalogueEntry]=arena_new(0)',
               '\tvar recipes: Arena[AtRecipeRange]=arena_new(0)',
               '\tvar words: Arena[AtSpan]=arena_new(0)',
               '\tvar data: Arena[u8]=arena_new(0)',
               f'\tvar ends: FixedArray[u32, {len(ends)}]=fixed_new()']
        text.extend(f'\tends[{j}]={v}' for j,v in enumerate(ends))
        text+=[f'\tif not at_recipe_append(edit recipes:, edit words:, edit data:, args: {literal}, cuts: ends.as_slice()): return false',
               '\tif not at_entry_append(edit entries:, recipe: recipes.at(0), archive: 7, key: 8): return false',
               '\tlet dir=at_entry_directory(entry: entries.at(0), words:, data:)',
               f'\treturn dir.argument=={arg} and dir.name.start=={offset} and dir.name.length=={size}']
    return '\n'.join(text)+'\n'


def verify(compare=False):
    from batch_probe import replay
    rows=inputs()
    raw=(shared.root/"shared/entry-vectors.tsv").read_text()
    if compare:
        assert raw==harvest(rows),"entry directory reference changed"
    answers=raw.splitlines()
    assert len(rows)==len(answers)==65
    return dict(**replay("entry","entry_vectors",program(rows,answers),len(rows)),rust_reference=compare)


if __name__=="__main__":
    import sys
    if sys.argv[1:]==["harvest"]:
        (shared.root/"shared/entry-vectors.tsv").write_text(harvest(inputs()))
    print(verify(True))
