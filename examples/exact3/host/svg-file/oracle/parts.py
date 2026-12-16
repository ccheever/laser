from pathlib import Path
import re
def joined():
    files=["vendor/base/text","vendor/base/radix","vendor/kernel/style/words"]+["vendor/num/"+x for x in "records decimal writer lib digits text utf8".split()]
    files+="types lib text xml pages natural vendor/base/order vendor/base/table css values vendor/base/fields vendor/base/number schema lower cascade attribute diagnostics".split()
    # Keep one source order for native, Wasm, and the mutation copies.
    code = "\n".join(line for x in files for line in Path(x+".lsrk").read_text().split("\n")
                     if not line.startswith(('from "fields.lsrk" import ', 'from "base_text.lsrk" import ')))
    names = re.findall(r"(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",code)
    assert len(names)==len(set(names)), "duplicate K declaration"
    return code
def collect(lib,xml):
    sniff=lib[lib.index("fn sniffing_reads"):lib.index("fn a_wordmark")]
    tests=xml[xml.index("fn template_only"):xml.index("fn the_root_tag")]
    attrs=lib[lib.index("fn the_natural_size"):lib.index("fn sniffing_reads")]
    body=Path("oracle/harvest.rs").read_text()
    body+=lib[lib.index("fn length_pixels"):lib.index("/// A minimal lowered")]
    for part in [sniff,tests]:
        body+="\n#[test]\n"+part.rsplit("#[test]",1)[0]
    body+="\n#[test]\nfn dimensions(){\n"
    for pairs in re.findall(r'n\(&\[(.*?)\]\)',attrs,re.S):
        text=" ".join(k+"='"+v+"'" for k,v in re.findall(r'\("(\w+)", "([^"]+)"\)',pairs))
        body+='natural(b"<svg '+text+'/>");\n'
    return body+"}\n"
def lit(raw):
    return 'b"'+''.join("\\x%02x"%b for b in bytes.fromhex(raw))+'"'
def vector_path(tag):
    return Path("oracle/"+("css_cases.txt" if tag=="CSS" else tag.lower()+"s.txt"))

def make_cases(log=None):
    cases=[Path("oracle/replay.lsrk").read_text(),Path("oracle/pages.lsrk").read_text()]
    counts={}
    for tag in ("VECTOR","XML","SIZE","CSS","FONT","VALUE","TREE","WORK","MSG","PROP","AUDIT"):
        if log is None:
            vectors = vector_path(tag).read_text().splitlines()
        else:
            vectors = re.findall(tag+r" ([^\n]*)",log)
            assert vectors==vector_path(tag).read_text().splitlines(), f"Rust {tag} vectors differ from committed inputs or results"
        counts[tag]=len(vectors)
        assert vectors
        for i,row in enumerate(vectors):
            if tag=="PROP":
                t,key,value,wire,kind,bits=row.split(":")
                expr=f"svg_prop_case(tag: {lit(t)},key: {lit(key)},value: {lit(value)},wire: {wire},kind: {kind},bits: {bits})"
                cases.append(f'@export_abi\npub fn test_svg_prop_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
                continue
            if tag=="MSG":
                code,line,t,key,value,want=row.split(":")
                expr=f"svg_msg_case(code: {code},line: {line},tag: {lit(t)},key: {lit(key)},value: {lit(value)},want: {lit(want)})"
                cases.append(f'@export_abi\npub fn test_svg_msg_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
                continue
            if tag=="WORK":
                s,start,left,rc=row.split(":")
                expr=f'svg_css_case(s: {lit(s)},tag: b"path",id: b"x",classes: b"b a b c",start: {start},code: {rc},work: {left},left: 0,want: b"")'
                cases.append(f'@export_abi\npub fn test_svg_work_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
                continue
            if tag=="VALUE":
                name,value,parent,want=row.split(":")
                expr=f"svg_value_case(name: {lit(name)},value: {lit(value)},parent: {parent},want: {lit(want)})"
                cases.append(f'@export_abi\npub fn test_svg_value_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
                continue
            if tag=="CSS":
                s,t,key,classes,work,left,want=row.split(":")
                expr=f"svg_css_case(s: {lit(s)},tag: {lit(t)},id: {lit(key)},classes: {lit(classes)},start: 1000000,code: 99,work: {work},left: {left},want: {lit(want)})"
                cases.append(f'@export_abi\npub fn test_svg_css_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
                continue
            a,b=row.split(":")
            expr=f"svg_sniff({lit(b)})=={a}" if tag=="VECTOR" else f"svg_{tag.lower()}_case(s: {lit(a)},want: {lit(b)})"
            cases.append(f'@export_abi\npub fn test_svg_{tag.lower()}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
    return counts,"\n".join(cases)

def documents(lib):
    return Path("oracle/documents.rs").read_text()+"\n"+lib[lib.index("#[cfg(test)]"):]
