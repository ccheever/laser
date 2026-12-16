"""Compile the real adapters against fixture types and K's generated bindings."""
from pathlib import Path as P
import hashlib, json, re
from sheet import style_defs
import gesture


ZERO = {"web_css_"+name for name in ("view_share","requests","view_site","publish","motion_request","motion_publish")}


def instrument(text):
    # Record a return only after the actual generated call succeeded.
    for m in reversed(list(re.finditer(r"k::(web_\w+)\(", text))):
        level = 1
        end = m.end()
        while level:
            level += (text[end] == "(") - (text[end] == ")")
            end += 1
        call = text[m.start():end]
        wrapped=f'crate::returned("{m[1]}",{call})'
        if m[1] in ZERO:
            wrapped=f'(if std::env::var("CSS_ZERO").as_deref()==Ok("{m[1]}") {{Ok(0)}} else {{{wrapped}}})'
        text = text[:m.start()] + wrapped + text[end:]
    return text


def gates(work, run):
    case = P("oracle/gates.rs").read_text()
    modules = []
    entries = {"default", "need", "seen", "missing"}
    calls = set()
    for module, stem in [("css_sheet","sheet"), ("motion","motion")]:
        text = gesture.adapter() if stem=="motion" else P("oracle/adapter",stem+".rs").read_text()
        text = text.replace("webcss_k","k")
        for name in re.findall(r"pub\(crate\) fn (\w+)", text):
            if name not in {"observed", "grow", "output"}:
                entries.add("motion_init" if stem=="motion" and name=="init" else name)
        calls.update(re.findall(r"k::(web_\w+)\(", text))
        if stem=="motion":
            text=re.sub(r"(?m)^fn (need|seen|missing)\(",r"pub(super) fn \1(",text)
            text+='''
fn locate_motion_wasm(_:&Path, photo:bool) -> Result<Vec<u8>,String>{
    assert!(photo);
    Ok(b"abc".to_vec())
}
'''
        modules.append("mod "+module+" {\n"+instrument(text)+"\n}")
    probes = re.findall(r"probe!\(\s*(\w+),\s*\[([^]]+)\]", case)
    names = [name for name,_ in probes]
    checked = {key for _,group in probes for key in re.findall(r"web_\w+",group)}
    assert sorted(names)==sorted(entries), (set(names)^entries,names)
    assert checked==calls, checked^calls
    # One monomorphization per control, linked together to avoid rebuilding
    # the native library and fixture for every entry.
    controls = "#[allow(non_camel_case_types)] enum Entry {"+",".join(names)+"}\n"
    controls += 'fn main(){ match std::env::args().nth(1).as_deref(){None=>exercise::<{usize::MAX}>(),\n'
    controls += "".join(f'Some("{key}")=>exercise::<{{Entry::{key} as usize}}>(),\n' for key in names)
    controls += '_=>unreachable!()}}\n'
    rows=[json.loads(s) for s in P("oracle/traces.txt").read_text().split("\n")[:-1]]
    _,_,tokens,[before],[[_,change]],[uses],source,start,want,lo,hi,_=next(r for r in rows if r[:2]==["trace","x"])
    _,text,_,resolved,ids,rules,wire=next(r for r in rows if r[0]=="resolve" and r[2])
    pairs=[]
    while wire:
        name,size,wire=wire.split(":",2)
        pairs.append((name,wire[:int(size)]))
        wire=wire[int(size):]
    site=next(s.split() for s in P("oracle/site.txt").read_text().splitlines() if s.startswith("196614 0 0 1 "))
    js=next(r[7] for r in rows if r[0]=="js" and r[1]==['"color:red;"'] and r[4:7]==[2,False,False])
    folded=next(r[2][0] for r in rows if r[0]=="fold" and r[1]==['\r"a"\r','"b"'])
    motion=P("oracle/motion.txt").read_text().splitlines()
    def emitted(key):
        return bytes.fromhex(next(s.split()[3] for s in motion if s.startswith(key+" ")))
    for label,key in [("js","7 4"),("helper","0 2"),("fix","0 3"),("runtime","7 0"),("rule","7 1")]:
        (work/(label+".bin")).write_bytes(emitted("emit "+key))
    (work/"file_map.rs").write_bytes(P("../shared/adapter/file_map.rs").read_bytes())
    bits,number=P("oracle/numbers.txt").read_text().splitlines()[1].split()
    _,prefix,body,normal=P("oracle/normalize.txt").read_text().splitlines()[0].split()
    first,second=[s.split()[2] for s in P("oracle/exports.txt").read_text().splitlines()[:2]]
    def string(s):
        return f"std::str::from_utf8(&{list(s.encode())}).unwrap()"
    vectors=f"""
    let expected_site=({site[4]}, {site[5]}, {site[6]});
    let tokens=[{','.join(map(string,tokens))}];
    let (before,change,uses)=({before},{change},{uses});
    let start={start};
    let updated={lo}..{hi};
    let digest: &[u8]=&{list(hashlib.sha256(b"abc").digest())};
    let bits={bits};
    let allowed=BTreeSet::from({ids});
    let pairs:Vec<(String,String)>=vec![{','.join(f'({string(k)}.into(),{string(v)}.into())' for k,v in pairs)}];
    """
    for key,value in dict(number=number,prefix=bytes.fromhex(prefix).decode(),body=bytes.fromhex(body).decode(),
                          normal=bytes.fromhex(normal).decode(),input=text,resolved=resolved,rules=rules,
                          folded=folded,js_attr_want=js,source=source,want=want,first=first,second=second,
                          style=emitted("style 62 2").decode()).items():
        vectors+=f"let {key}={string(value)};\n"
    defs=style_defs()+"\nimpl StyleId {const ALL:[Self;1]=[Self::PaddingTop];}"
    case=(case.replace("// INSERT_ADAPTER","\n".join(modules)).replace("// INSERT_VECTORS",vectors)
          .replace("// INSERT_STYLES",defs).replace("// INSERT_CONTROLS",controls))
    (work/"gates.rs").write_text(case)
    run("rustc","--edition=2021","gates.rs","-L",".","-lstatic=webcss","-o","gates",cwd=work)
    assert run(work/"gates").strip()=="matched"
    refused=[]
    for name in names:
        result=run(work/"gates",name,reject=True)
        assert f"missing K return for {name} (" in result,(name,result[-500:])
        refused.append(name)
    for name in sorted(ZERO):
        result=run("env","CSS_ZERO="+name,work/"gates",reject=True)
        assert "panicked at" in result and ("missing K return" in result or "assertion" in result or "no entry found" in result),result[-500:]
    return dict(zero_controls=sorted(ZERO),entries=len(entries),refused=len(refused),names=refused,bindings=sorted(calls))
