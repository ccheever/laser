"""Generate the Rust-facing projection, never a production K declaration."""
from schema import definitions

def variant(name, v, style, args):
    prefix = name + ("::"+v if v else "")
    if style == "unit":
        return prefix
    if style == "tuple":
        return prefix + "(" + args[0] + ")"
    return prefix + " { " + ", ".join(args) + " }"

def generate(capture):
    result = ['''use crate::{*, anatomy::*, members::*, params::*, tool::*};
pub trait Transfer {
    fn transfer(self) -> Self;
}
pub fn through<T: Transfer>(value:T) -> T {value.transfer()}
''']
    if capture:
        result.append(r'''
fn put(t:u32,v:u32,f:&[u64])->Vec<u64> {
    crate::capture::emit(format!("row\t{t}\t{v}\t{}", f.iter().map(u64::to_string).collect::<Vec<_>>().join(",")));
    f.to_vec()
}
''')
    else:
        result.append('''
fn put(t:u32,v:u32,f:&[u64])->Vec<u64> {
    let mut cursor=[0;2];
    let mut row=[0;4];
    let mut cells=vec![0;f.len()];
    let id=members_ffi::cs_member_put(t,v,f,&mut cursor,&mut row,&mut cells).unwrap();
    assert_eq!(id,0,"type {t} variant {v}");
    assert_eq!(row,[t,v,0,u32::try_from(f.len()).unwrap()],"invalid K row");
    assert_eq!(cursor,[1,row[3]]);
    cells
}
''')
    nested = {n for _,n,_ in definitions()}
    for t, name, variants in definitions():
        result.append(f"impl Transfer for {name} {{ fn transfer(self) -> Self {{ match self {{")
        if name == "Step":
            tags = []
        for tag,(v,style,fields) in enumerate(variants):
            names = [k for k,_ in fields]
            pat = variant(name,v,style,names)
            if name == "Step":
                tags.append(f"Step::{v} {{..}} => {tag},")
            result.append(pat+" => {")
            pack,read = [],[]
            for i,(key,ty) in enumerate(fields):
                ty=ty.replace("crate::","")
                cell = f"cells[{i}]"
                field = str(i)
                if ty == "f64":
                    field,back=f"{key}.to_bits()",f"f64::from_bits({cell})"
                elif ty == "bool":
                    field,back=f"u64::from({key})",f"{cell}!=0"
                elif ty == "i32":
                    field=f"u64::from(u32::from_ne_bytes({key}.to_ne_bytes()))"
                    back=f"i32::from_ne_bytes(u32::try_from({cell}).unwrap().to_ne_bytes())"
                elif ty in ("u32","u16","usize"):
                    field=f"u64::from(u32::try_from({key}).unwrap())"
                    back=f"{ty}::try_from({cell}).unwrap()"
                else:
                    if ty in nested:
                        result.append(f"let {key}=through({key});")
                    if ty.startswith("Option<"):
                        field=f"if {key}.is_some() {{{i}}} else {{u32::MAX as u64}}"
                        if ty[7:-1] in nested:
                            result.append(f"let {key}={key}.map(through);")
                    if ty in ("Vec<ParamAttr>","Vec<Mark>","Vec<PartDecl>","Vec<MembersLine>","Vec<ComponentParam>"):
                        result.append(f"let {key}: {ty}={key}.into_iter().map(through).collect();")
                    back=f"{{ assert_eq!({cell},{field},\"invalid K handle\"); {key} }}"
                pack.append(field)
                read.append(back if style=="tuple" else f"{key}: {back}")
            binding="cells" if fields else "_"
            result.append(f"let {binding}=put({t},{tag},&[{','.join(pack)}]);")
            result.append(variant(name,v,style,read)+" },")
        result.append("} } }")
        if name=="Step":
            result.append("pub(crate) fn step_tag(s:&Step)->u32 {match s {"+"".join(tags)+"}}")
    return "\n".join(result)

def project(src, capture):
    (src/"transfer.rs").write_text(generate(capture))
    with (src/"lib.rs").open('a') as f:
        f.write("\nmod transfer;\n" if capture else "\n#[doc(hidden)] pub mod transfer;\n")
    def change(path,old,new):
        f=src/(path+".rs")
        s=f.read_text()
        assert s.count(old)==1,old
        f.write_text(s.replace(old,new))
    # These are the individual publication boundaries of the unported parser.
    for path,fn,ty in [("steps","step","Step"),("steps","test_decl","TestDecl"),
                       ("params","param","ComponentParam"),("sequence","sequence","Sequence"),
                       ("anatomy","part_decl","PartDecl")]:
        sig=f"fn {fn}(&mut self) -> R<{ty}> {{"
        change("parser/"+path,sig,sig+f"\n self.input_{fn}().map(crate::transfer::through)\n }}\n fn input_{fn}(&mut self) -> R<{ty}> {{")
    for name,ty,site in [("parser/tool","Tool","c.tools.push("),
                         ("parser/component","MembersLine","c.members.lines.push("),
                         ("parser","Deferred","deferred.push(")]:
        f=src/(name+".rs")
        text=f.read_text()
        needle=site+ty+" {"
        assert needle in text
        cursor=0
        while (i:=text.find(needle,cursor))>=0:
            j=text.index('});',i)
            text=text[:i]+site+'crate::transfer::through('+text[i+len(site):j]+'})'+text[j+1:]
            cursor=j+1
        f.write_text(text)
