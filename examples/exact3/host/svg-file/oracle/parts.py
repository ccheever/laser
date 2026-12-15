from pathlib import Path
import re
def joined():
    files=["vendor/base/text"]+["vendor/num/"+x for x in "records decimal writer lib digits text utf8".split()]
    files+="types lib text xml natural vendor/base/order vendor/base/table alnum css values vendor/base/number schema lower cascade attribute diagnostics".split()
    return "\n".join(Path(x+".lsrk").read_text() for x in files)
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
def make_cases(log):
    cases=[Path("oracle/replay.lsrk").read_text()]
    counts={}
    for tag in ("VECTOR","XML","SIZE","CSS","FONT","VALUE","TREE"):
        vectors=re.findall(tag+r" ([^\n]*)",log)
        counts[tag]=len(vectors)
        assert vectors
        Path("oracle/"+(tag.lower()+"_cases.txt" if tag=="CSS" else tag.lower()+"s.txt")).write_text("\n".join(vectors)+"\n")
        for i,row in enumerate(vectors):
            if tag=="VALUE":
                name,value,parent,want=row.split(":")
                expr=f"svg_value_case(name: {lit(name)},value: {lit(value)},parent: {parent},want: {lit(want)})"
                cases.append(f'@export_abi\npub fn test_svg_value_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
                continue
            if tag=="CSS":
                s,t,key,classes,work,left,want=row.split(":")
                expr=f"svg_css_case(s: {lit(s)},tag: {lit(t)},id: {lit(key)},classes: {lit(classes)},work: {work},left: {left},want: {lit(want)})"
                cases.append(f'@export_abi\npub fn test_svg_css_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
                continue
            a,b=row.split(":")
            expr=f"svg_sniff({lit(b)})=={a}" if tag=="VECTOR" else f"svg_{tag.lower()}_case(s: {lit(a)},want: {lit(b)})"
            cases.append(f'@export_abi\npub fn test_svg_{tag.lower()}_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {expr}\n')
    return counts,"\n".join(cases)

def documents(lib):
    return Path("oracle/documents.rs").read_text()+"\n"+lib[lib.index("#[cfg(test)]"):]
