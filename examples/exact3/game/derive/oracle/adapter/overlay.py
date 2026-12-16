"""Apply only to a disposable, private game workspace. Never edit tests."""
import os,sys,shutil,subprocess as sp,re
from pathlib import Path
here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent))
from native import work,laser,join
root=Path(os.environ["RUST_TREE"])
ref=work/"ref"
def replace(src,a,b):
    assert a in src,a
    return src.replace(a,b)
def splice(src,start,end,text):
    a=src.index(start)
    b=src.index(end,a)
    return src[:a]+text+src[b:]

def bridge():
    source=join(work)
    reducer=Path("list.lsrk").read_text().split("// Section ids")[0]
    seed=reducer.replace("gdr_deadline","gdr_deadline_min").replace("ends[i]>latest","ends[i]<latest").replace("latest: u64=0","latest: u64=18446744073709551615")
    (work/"derive.lsrk").write_text(source+"\n"+seed)
    sp.run([laser,"build",work/"derive.lsrk","--release","--lean","--static-lib",work/"libgdr.a","--emit-abi",work/"abi"],check=True)
    sp.run(["rustc","-O","--edition=2021","--crate-name=gdr","--cfg","gdr_checked","--crate-type=rlib",here/"bridge.rs","-L",work,"-lstatic=gdr","-o",work/"libgdr.rlib"],check=True)

def listing(s):
    s=replace(s,'if section == "tracks" {','let section_id=gdr::gdr_section(section.to_string().as_bytes(),tracks_seen,false).unwrap();\n            if section_id==5 || section_id==9 {')
    s=replace(s,"if tracks_seen {","if section_id==9 {")
    s=splice(s,"                let mut paths = Vec::new();","            } else {",'''                let found=bindings(out.tracks.iter().map(|(ty,_,_)|(5,ty)));
                for (plan,(path,_,_)) in found.iter().zip(&out.tracks) {
                    if plan.column.code==3 {
                        return Err(Error::new_spanned(path,"tracked path is given twice; classify its fields once"));
                    }
                }
''')
    s=replace(s,'match section.to_string().as_str() {','match section_id {')
    for i,name in enumerate(["saved","engine_saved","derived","engine","looks","tracks","resources","cues"]):
        s=s.replace(f'"{name}" => &mut',f'{i} => &mut')
    s=replace(s,'if !into.is_empty() {','if gdr::gdr_section(section.to_string().as_bytes(),false,!into.is_empty()).unwrap()==10 {')
    s=splice(s,"        let fields = sections","        let deadline =", "        let fields=sections.tracks.get(binding.track as usize);\n")
    s=splice(s,"let ends: &[::exact_game_core::Tick]",'\n                }','''let values: &[Option<::exact_game_core::Tick>]=&[#(::exact_game_core::Track::deadline(&self.#fields)),*];
                    let mut ticks=[0u64; #count];
                    let mut finite=[0u8; #count];
                    for (i,t) in values.iter().enumerate() {
                        if let Some(t)=t { ticks[i]=t.0; finite[i]=1; }
                    }
                    extern crate gdr; gdr::latest_max(&ticks,&finite).map(::exact_game_core::Tick)''')
    s=replace(s,'let deadline = fields.map(|(_, fields, plain)| {','let deadline = fields.map(|(_, fields, plain)| { let count=fields.len();')
    s+="\n"+(here/"list.rs").read_text()
    s=replace(s,"    let component =", '''    let input_rows=[&sections.saved,&sections.engine_saved,&sections.derived,&sections.engine,&sections.looks]
        .into_iter().enumerate().flat_map(|(s,group)|group.iter().map(move |ty|(s as u32,ty)))
        .chain(sections.tracks.iter().map(|(ty,_,_)|(5,ty)))
        .chain(sections.resources.iter().map(|ty|(6,ty)));
    let mut plans=bindings(input_rows).into_iter();
    let writer=|p:&gdr::GdrComponent| if p.engine!=0 {
        (quote!(ByEngine),quote!(Engine))
    } else { (quote!(ByGame),quote!(Game)) };
    let component =''')
    s=splice(s,"    let saved = sections","        let name = quote!",'''    for ty in sections.saved.iter().chain(sections.engine_saved.iter()) {
        let plan=plans.next().unwrap().column;
        let (writer,by)=writer(&plan);
''')
    s=splice(s,"    let derived = sections","        let name = written",'''    for ty in sections.derived.iter().chain(sections.engine.iter()) {
        let plan=plans.next().unwrap().column;
        let (writer,by)=writer(&plan);
''')
    s=replace(s,"    let mut emitted = Vec::new();","")
    s=replace(s,"        let path = quote!(#ty).to_string();","")
    s=splice(s,"        if emitted.contains(&path)", "        let name = written",'''        let binding=plans.next().unwrap();
        let plan=binding.column;
        if plan.code==2 {continue;}
        assert_eq!(plan.code,0);
''')
    s=replace(s,"for ty in &sections.resources {","for ty in &sections.resources { let plan=plans.next().unwrap().column;")
    for group in ["columns","looks","resources"]:
        s=replace(s,group+".len(), quote!(","plan.index as usize, quote!(")
    return s

def data(s):
    s=replace(s,"    explicit_tag: bool,", "    flags: u8,")
    s=replace(s,"            explicit_tag,","            flags: slots[i].flags as u8,")
    s=replace(s,"let mut out: Vec<Field> = Vec::new();","let mut out: Vec<Field> = Vec::new(); let mut slots=vec![gdr::GdrSlot::default();fields.len()];")
    s=replace(s,"let mut variants = Vec::new();","let mut variants = Vec::new(); let mut tags=vec![gdr::GdrSlot::default();data.variants.len()];")
    s=replace(s,"let mut seen = Vec::new();","let mut clauses=Vec::new();")
    s=replace(s,"if seen.contains(&key) {",'''clauses.push(match key {"extent"=>0,"step"=>1,"group"=>2,_=>3});
        if gdr::gdr_about(0,0,&[],1,&clauses).unwrap().code!=0 {''')
    s=replace(s,"seen.push(key);","")
    s=replace(s,"if !input.generics.params.is_empty() {","if gdr::gdr_type(!input.generics.params.is_empty(),false,false,false).unwrap()==1 {")

    s=replace(s,'if !["ticks", "srgb8"].contains(&unit.value().as_str()) {','if gdr::gdr_about(0,0,unit.value().as_bytes(),0,&[]).unwrap().code!=0 {')
    s=replace(s,'if out.retired.contains(&tag) {','if gdr::select(&out.retired,tag)!=u32::MAX {')
    s=replace(s,'match head(&field.ty).as_deref() {','let h=head(&field.ty); let reason=gdr::gdr_head(h.as_deref().unwrap_or("").as_bytes(),a.owned).unwrap(); match h.as_deref() {')
    s=replace(s,'Some(kind @ ("Vec" | "String")) if !a.owned','Some(kind) if reason==7')
    s=replace(s,'Some(kind @ ("Cell" | "RefCell" | "UnsafeCell" | "OnceCell" | "Mutex" | "RwLock"))','Some(kind) if reason==11')
    s=splice(s,'let tag = a.tag.unwrap_or(', 'return Err(Error::new(field.span(), format!("tag', '''let decision=gdr::gdr_slot(&mut slots,i as u32,retired,explicit_tag,a.default,a.owned,gdr::CHECKED,a.tag.unwrap_or_default()).unwrap();
        let tag=decision.tag;
        assert_ne!(decision.code,4,"tag overflow");
        if decision.code==5 {
            ''')
    s=replace(s,"if retired.contains(&tag) {","if decision.code==6 {")
    s=splice(s,'let tag = va.tag.unwrap_or(', 'return Err(Error::new(v.span()', '''let decision=gdr::gdr_slot(&mut tags,variants.len() as u32,&[],va.tag.is_some(),false,false,gdr::CHECKED,va.tag.unwrap_or_default()).unwrap();
                let tag=decision.tag;
                assert_ne!(decision.code,4,"tag overflow");
                if decision.code==5 {
                    ''')
    s=replace(s,'let short = ty.to_string();','let short = ty.to_string(); let id=gdr::gdr_id(name.as_bytes()).unwrap();')
    s=replace(s,'__d::fnv1a(#name.as_bytes())','#id')
    s=splice(s,'    let reads = fields.iter()', '    let name_of =', '''    let (encode,get)=actions(fields,true,false);
    let bindings=fields.iter().map(|f|&f.binding);
    let decode=quote!{
        let mut c=__d::Cursor::default();
        c.plan(r,__DATA_ID,__DATA_SLOTS)?;
        #get
        let value=Self { #(#members: #bindings.expect("K field"),)* };
        c.finish(r);
        Ok(value)
    };
''')
    s=replace(s,'encode: quote!(#(__d::Data::encode(&self.#members, w);)*),','encode,')
    s=splice(s,'        let planned = fields.iter()', '        alts.push(', '''        let flags:Vec<_>=fields.iter().map(|f|f.flags).collect();
        let planned=gdr::gdr_planned(&flags,!retired.is_empty()).unwrap();
        let (put,get)=actions(fields,planned,true);
        let vid=gdr::gdr_variant(gdr::gdr_id(enum_name.as_bytes()).unwrap(),*tag).unwrap();
        let fp=gdr::gdr_print(enum_name.as_bytes(),name.as_bytes()).unwrap();
        encodes.push(quote!{
            Self::#ident { #(#members: #bindings),* }=>{ w.u32(#tag); #put }
        });
        let index=vi as u32;
        decodes.push(quote!{
            #index=>{
                let mut c=__d::Cursor::default();
                if #planned { c.plan(r,__DATA_ALTS[#vi].id,__DATA_ALTS[#vi].slots)?; }
                #get
                let value=Self::#ident { #(#members: #bindings.expect("K field"),)* };
                c.finish(r);
                Ok(value)
            }
        });
''')
    s=replace(s,'__d::variant_id(__DATA_ID, #tag)','#vid')
    s=replace(s,'__d::variant_fingerprint(#enum_name, #name)','#fp')
    s=replace(s,'let decode = quote! {\n        match r.u32()? {','let tags=variants.iter().map(|(_,t,_,_)|t);\n    let decode = quote! {\n        let tag=r.u32()?;match ::gdr::select(&[#(#tags),*],tag) {')
    s=replace(s,'tag => Err(__d::DecodeError::UnknownVariant','_ => Err(__d::DecodeError::UnknownVariant')
    return s+"\n"+(here/"shell.rs").read_text()

def assets(s):
    s=replace(s,'if clause != "facts" {','if !gdr::gdr_facts(clause.to_string().as_bytes()).unwrap() {')
    return replace(s,'consts.push(quote! { #vis const #name: #ty = <#ty>::named(#path); });','''let type_name=match ty {
            syn::Type::Path(t)=>t.path.segments.last().map(|s|quote!(#s).to_string()),
            _=>None,
        };
        let k=gdr::gdr_asset_kind(type_name.as_deref().unwrap_or("").as_bytes()).unwrap();
        let len=d.facts.len() as u32;
        let row=gdr::gdr_asset(path.value().as_bytes(),k,code as u32,line,0,len,len).unwrap();
        if row.code!=0 {return Err(syn::Error::new(path.span(),"a rectangle is written `<picture path>#<name>`"));}
        let id=row.handle;let key=row.key;let line=row.line;let code=row.generated!=0;
        let handle=match k {
            3=>quote!(#ty { picture: ::exact_game_asset::Picture(#id), key:#key }),
            0=>quote!(<#ty>::named(#path)),
            _=>quote!(#ty(#id)),
        };
        consts.push(quote! { #vis const #name: #ty = #handle; });''')

def library(s):
    s=replace(s,'''let package = identity.replace('-', "_").to_uppercase();''','''let mut suffix=vec![0u8; identity.len().saturating_mul(4).min(u32::MAX as usize)];
    let n=gdr::gdr_package(identity.as_bytes(),&mut suffix).unwrap();
    let package=std::str::from_utf8(&suffix[..usize::try_from(n).unwrap()]).unwrap();''')
    return replace(s,'.and_then(|s| s.parse::<u64>().ok());','''.and_then(|s|{
                    let parsed=gdr::gdr_description(s.as_bytes()).unwrap();
                    (parsed.code==0).then_some(parsed.value)
                });''')

def development(s):
    s=replace(s,"!matches!(declaration.data, syn::Data::Enum(_)) || !declaration.generics.params.is_empty()", "!gdr::gdr_commands(matches!(declaration.data,syn::Data::Enum(_)),!declaration.generics.params.is_empty()).unwrap()")
    s=replace(s,'pub fn only(input: TokenStream) -> TokenStream {','''pub fn only(input: TokenStream) -> TokenStream {
    // rustc knows the target flags. Emit just the combinations K selects.
    let mut selected=Vec::new();
    for (d,debug) in [(false,quote!(not(debug_assertions))),(true,quote!(debug_assertions))] {
        for (e,enabled) in [(false,quote!(not(exact_game_development))),(true,quote!(exact_game_development))] {
            if gdr::gdr_development(d,e).unwrap() { selected.push(quote!(all(#debug,#enabled))); }
        }
    }''')
    return replace(s,"any(debug_assertions, exact_game_development)","any(#(#selected),*)")

def overlay():
    ref.mkdir(exist_ok=True)
    for p in root.iterdir():
        if p.name!="game" and not (ref/p.name).exists(): (ref/p.name).symlink_to(p)
    if not (ref/"game").exists(): shutil.copytree(root/"game",ref/"game",symlinks=True)
    src=ref/"game/derive/src"
    for f,fn in [("lib",library),("list",listing),("data",data),("assets",assets),("development",development)]:
        (src/f"{f}.rs").write_text(fn((root/f"game/derive/src/{f}.rs").read_text()))
    for p in (src/"tests").iterdir(): assert p.read_bytes()==(root/"game/derive/src/tests"/p.name).read_bytes()
    return environment()

def environment():
    # classified and deadline invoke standalone rustc, outside Cargo. Supply
    # exactly the same linked bridge as Cargo supplies to dependent tests.
    tools=work/"bin"
    tools.mkdir(exist_ok=True)
    rustc=tools/"rustc"
    rustc.write_text('''#!/usr/bin/env python3
import sys,os
args=sys.argv[1:]
if any(a.endswith("/check.rs") for a in args): args+=["--extern","gdr="+os.environ["GDR_LIB"]]
os.execv(os.environ["GDR_RUSTC"],["rustc",*args])
''')
    rustc.chmod(0o755)
    lib=work/"libgdr.rlib"
    opts=f"--extern=gdr={lib} -Ldependency={work}"
    return {**os.environ,"PATH":f"{tools}:"+os.environ["PATH"],"GDR_LIB":str(lib),"GDR_RUSTC":shutil.which("rustc"),"RUSTFLAGS":opts,"RUSTDOCFLAGS":opts,"CARGO_TARGET_DIR":str(work/"integrated"),"RUST_TEST_THREADS":"2"}

def integration():
    bridge()
    env=overlay()
    counts={}
    for p in ("derive","asset"):
        log=work/f"{p}.log"
        with log.open("w") as out:
            status=sp.run(["cargo","test","--offline","--locked","-p","exact-game-"+p],cwd=ref/"game",env=env,stdout=out,stderr=sp.STDOUT)
        if status.returncode:
            print(log.read_text()[:2400],log.read_text()[-1200:])
            raise RuntimeError(log)
        counts[p]=sum(map(int,re.findall(r"test result: ok\. (\d+) passed",log.read_text())))
        assert counts[p]>0
        print(p,counts[p],flush=True)
        counts[p+"_ignored"]=sum(map(int,re.findall(r"(\d+) ignored",log.read_text())))
    for p,key,case in [("derive","DEADLINE","the_generated_latest_end_runs"),("asset","FIELDS","a_handle_is_its_paths_hash_in_eight_bytes")]:
        result=sp.run(["cargo","test","--offline","--locked","-p","exact-game-"+p,case],
                      cwd=ref/"game",env={**env,"GDR_OMIT_"+key:"1"},capture_output=True,text=True)
        assert result.returncode and case in result.stdout and "test result: FAILED" in result.stdout,result
        counts[key+"_omission_refused"]=True
    print(counts,flush=True)
    return counts
if __name__=="__main__": integration()
