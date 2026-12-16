from pathlib import Path as P
import json, os, subprocess
from motion import function
from sheet import lit, style_defs


def harness(root):
    def read(name):return (root/"web/src"/(name+".rs")).read_text()
    css=read("css_sheet")
    styles=read("styles")
    regions=read("regions")
    shell="""
#![allow(dead_code)]

mod regions{
    pub struct Document{pub activation:std::ops::Range<usize>, pub shape_bytes:usize,pub view:std::ops::Range<usize>,pub edits:Vec<Edit>}
    pub struct Edit{pub range:std::ops::Range<usize>}
    impl Document{
"""
    shell+="pub(crate) "+function(regions,"remap_ranges","    ")+"\n}}\n"
    shell+=function(read("projection"),"escape")+"\nmod styles{use std::borrow::Cow;\n"
    shell+=styles[styles.index("pub(crate) enum HtmlCss"):styles.index("#[derive(Default)]")]
    shell+="}\nmod sanitize{pub "+function(read("sanitize"),"escape_inline_script")+"\npub "+function(read("sanitize"),"escape_inline_style")+"\n}"
    shell+="\nmod resource{pub "+function(read("resource"),"quote")+"\n}\n"
    shell+=function(css,"fold_js_style_parts")+"\n"
    shell+=style_defs().split("mod styles {")[0]+P("oracle/js.rs").read_text()
    shell=shell.replace("mod styles{", "mod styles{"+style_defs().split("mod styles {")[1].rsplit("}",1)[0])
    shell+=css[css.index("fn split_declarations"):css.index("fn base36_class")]
    shell+=css[css.index("fn base36_class"):css.index("    pub(crate) fn init_for_build")]
    shell+=css[css.index("    pub(crate) fn init("):css.index("    pub(crate) fn finalize(")]
    shell+=css[css.index("    pub(crate) fn finalize("):css.index("#[cfg(test)]")]
    return shell+P("oracle/traces.rs").read_text().replace("fn main(){","fn main(){\n    attributes();")


def harvest(root,work,run,vectors,compare=False):
    output=run("cargo","build","--offline","--locked","--message-format=json","-p","serde_json","--target-dir",work/"serde",cwd=root)
    libs=[P(f) for s in output.splitlines() if s.startswith("{") for f in json.loads(s).get("filenames",[]) if f.endswith(".rlib")]
    lib=next(p for p in libs if p.name.startswith("libserde_json"))
    search=sum((["-L","dependency="+str(d)] for d in sorted({p.parent for p in libs})),[])
    (work/"traces.rs").write_text(harness(root))
    run("rustc","--edition=2021","-O","traces.rs","--extern","serde_json="+str(lib),*search,"-o","traces",cwd=work)
    vectors("traces",run(work/"traces"))
    if compare: return generated(root,work,run,search,lib)


def b(s):return lit(s.encode().hex())


def tests(lines):
    for i,line in enumerate(P("oracle/traces.txt").read_text().split("\n")[:-1]):
        op,*data=json.loads(line)
        begin=[f"pub fn test_web_css_{op}_{i}() -> bool:","\tfacets fuel"]
        if op=="rank":
            css,last,want,attr=data
            begin.append(f"\treturn web_css_test_rank(css: {b(css)}, last: {b(last)}, want: {b(want)}, attr: {b(attr)})")
        if op=="attr":
            tag,s,want=data
            begin.append(f"\treturn web_css_test_attr(tag: {tag}, css: {b(s)}, want: {b(want)})")
        if op=="trace":
            css,tokens,snap,delta,uses,source,start,want,a,z,attrs=data
            assert len(snap)==len(delta)==len(uses)==1
            args=[f"css: {b(css)}",f"tokens: {b(''.join(tokens))}",f"before: {snap[0]}",f"change: {delta[0][1]}",f"uses: {uses[0]}",f"source: {b(source)}",f"start: {start}",f"want: {b(want)}",f"a: {a}",f"z: {z}",f"attrs: {b(''.join(attrs))}"]
            begin.append("\treturn web_css_test_trace("+", ".join(args)+")")
        if op=="resolve":
            text,allowed,want,used,rules,pairs=data
            begin.append(f"\treturn web_css_test_resolve(text: {b(text)}, allow: {int(allowed)}, want: {b(want)}, mask: {sum(1<<x for x in used)}, rules: {b(rules)}, pairs: {b(pairs)})")
        if op=="js":
            parts,prefix,live,kind,dev,link,want,uses=data
            items=parts+live
            begin.append("\tvar ends: FixedArray[u32, 16]=fixed_new()")
            for j in range(len(items)):
                begin.append(f"\tends[{j}]={len(''.join(items[:j+1]).encode())}")
            begin.append(f"\treturn web_css_test_js(text: {b(''.join(items))}, ends: ends.as_slice().take({len(items)}), prefix: {prefix}, live: {len(parts)}, hoist: {kind}, dev: {str(dev).lower()}, link: {str(link).lower()}, want: {b(want)}, charged: {len(uses)})")
        if op=="fold":
            parts,want=data
            for name,items in [("ends",parts),("expected",want)]:
                begin.append(f"\tvar {name}: FixedArray[u32, 16]=fixed_new()")
                for j in range(len(items)):
                    begin.append(f"\t{name}[{j}]={len(''.join(items[:j+1]).encode())}")
            begin.append(f"\treturn web_css_test_fold(text: {b(''.join(parts))}, ends: ends.as_slice().take({len(parts)}), want: {b(''.join(want))}, expected: expected.as_slice().take({len(want)}))")
        lines.append("\n".join(begin))


def generated(root,work,run,search,lib):
    src=harness(root).split("fn main(){")[0]+P("oracle/generated.rs").read_text()
    (work/"file_map.rs").write_bytes(P("../shared/adapter/file_map.rs").read_bytes())
    (work/"generated.rs").write_text(src)
    run("rustc","--edition=2021","-O","generated.rs","--extern","serde_json="+str(lib),*search,
        "-L",".","-lstatic=webcss","-o","generated",cwd=work)
    counts=json.loads(run(work/"generated"))
    assert counts==[1000000]*4
    return dict(zip(["fold","resolve","install","publish"],counts))
