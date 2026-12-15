"""Instrument copies of the reference test drivers, never the oracle crate."""
from pathlib import Path
import os, re

root = Path(os.environ["RUST_TREE"])
tests = root / "store/collection-api/tests"
out = Path(os.environ["S"])

def fixtures(path, name, extra="", edits=()):
    src = (tests / path).read_text()
    cases = re.findall(r'#\[test\]\s+fn (\w+)\(',src)
    for old,new in edits:
        assert old in src,old
        src=src.replace(old,new)
    (out / (name+".rs")).write_text(src.replace("#[test]", "")+"\n"+extra+
        "\npub fn cases() {\n"+"\n".join(f"    {t}();" for t in cases)+"\n}\n")

fixtures("ports.rs","ports",edits=[
    ("let bytes = encode(&SCHEMA, value).unwrap();",
     "let bytes = encode(&SCHEMA, value).unwrap();\n    sweep::<T>(&SCHEMA, &bytes);"),
])
fixtures("source.rs","source",edits=[("Kind, Plan, PlanRefusal","Kind, Plan as RustPlan, PlanRefusal")])
for name in ["edges","seeds"]:
    fixtures("origin/"+name+".rs",name)
fixtures("origin.rs","origin",edits=[
    ("OriginHead, OriginInterim,","OriginHead, OriginInterim as RawOrigin,"),
    *[(f'#[path = "origin/{n}.rs"]\nmod {n};',f'mod {n} {{ include!(concat!(env!("S"),"/{n}.rs")); }}') for n in ["edges","seeds"]]
])
fixtures("support/apart_index.rs","apart",edits=[
    ("use super::*;", ""),
    ("let own_puts = (mark.puts)(&own, &own_prefix, &batch);",
     """let own_puts = (mark.puts)(&own, &own_prefix, &batch);
        for c in [&own,&other] {
            let record=key(c,0);
            let mut input=own_prefix.to_vec();
            input.extend(super::wire(&record));
            input.extend(super::wire(&fields[1].number));
            let entries:Vec<_>=batch.entries().map(|(k,v)|(k.to_vec(),v.map(|x|x.to_vec()))).collect();
            input.extend(super::wire(&(u32::try_from(entries.len()).unwrap())));
            for (k,v) in entries {input.extend(super::wire(&k));input.extend(super::wire(&v));}
            super::emit(54,&input,found as u32,&super::wire(&own_puts(&record)));
        }""")])

# These unit tests require private access to advance_ordered, the retained
# map and corrupt heads. Inject observers around the original implementations.
origin=(tests.parent/"src/origin.rs").read_text()
unit=(tests.parent/"src/origin/tests.rs").read_text()
origin=origin[origin.index("use crate::*;"):origin.index("mod tests;")]
origin=origin.replace("use crate::*;","use super::*;")
origin=origin.replace("    pub fn admit(\n", """    pub fn admit(catalog: &'a Descriptor<'a>, app_id: &'a str, name: &'a str) -> Result<Self, OriginRefusal> {
        let v=Self::raw_admit(catalog,app_id,name);
        answer(40,&[spec(catalog),names(app_id,name),vec![0]].concat(),v.as_ref().map(|_|vec![]).map_err(Clone::clone));
        v
    }
    fn raw_admit(
""")
origin=origin.replace("self.uncertain = Some(outcome);","emit(41,&[1+outcome as u8],0,&[]); self.uncertain = Some(outcome);")
origin=origin.replace("        let names_match", """        let v=self.raw_open(app_id,name);
        answer(42,&names(app_id,name),v.clone().map(head));
        v
    }
    fn raw_open(&mut self,app_id:&str,name:&str)->Result<OriginHead,OriginRefusal>{
        let names_match""").replace("impl OriginPort for OriginInterim<'_>", "impl OriginInterim<'_>")
origin=origin.replace("        self.blocked.clone().map_or_else(|| self.recovered(), Err)", """        let v=self.blocked.clone().map_or_else(|| self.recovered(), Err);
        answer(45,&[],v.clone().map(head));
        v""")
obs=Path("oracle/origin_vectors.rs").read_text()
helper=obs[obs.index("fn names("):obs.index("impl<'a> OriginInterim")]
edit=obs[obs.index("        let op = e.op;"):obs.index("        let r = self.0.edit(e);")]
origin=origin.replace("    fn advance_ordered<const PROJECTED: bool>(", """    fn advance_ordered<const PROJECTED: bool>(&mut self,e:Edit,mut visit:impl FnMut(usize))->AdvanceResult{
"""+edit+"""
        let mut count=0u32;
        let result=self.raw_advance::<PROJECTED>(e,|n|{visit(n);count+=u32::try_from(n).unwrap()});
        match result.clone(){
            Ok(None)=>emit(43,&b,316,&[]),
            Ok(Some(h))=>answer(43,&b,Ok(head(h))),
            Err(why)=>answer(43,&b,Err(why))
        }
        emit(47,&[],count,&[]);
        result
    }
    fn raw_advance<const PROJECTED: bool>(""")
origin=origin.replace("    fn read_with(\n","""    fn read_with(&self,from:&Cut,reverse:bool,limit:usize,materialize:impl FnMut(&Presented)->Presented)->Result<OriginWindow,OriginRefusal>{
        let v=self.raw_read(from,reverse,limit,materialize);
        answer(44,&[wire(from),wire(&reverse),wire(&(u32::try_from(limit).unwrap()))].concat(),
            v.clone().map(|w|[head(w.head),wire(&w.rows)].concat()));
        emit(47,&[],v.as_ref().map_or(0,|w|u32::try_from(w.rows.len()).unwrap()),&[]);
        v
    }
    fn raw_read(
""")
# No extra Head events inside advance or read. Only observe external calls.
origin=origin.replace('let head = self.head()?;', 'let head = self.blocked.clone().map_or_else(|| self.recovered(), Err)?;')
unit=unit.replace("use super::*;","").replace("#[test]","").replace("origin.stored = stored;","origin.stored = stored; emit(46,&stored.map_or(vec![],head),0,&[]);")
unit=unit.replace("origin.stored = Some(OriginHead::default());","origin.stored = Some(OriginHead::default()); emit(46,&head(OriginHead::default()),0,&[]);")
(out/"private.rs").write_text(origin+helper+unit+"""
pub fn run(){
    origin_storage_work_is_bounded_at_two_sizes();
    origin_open_refuses_a_missing_or_malformed_head();
}
""")
lib=(tests.parent/"src/lib.rs").read_text()
with (out/"private.rs").open("a") as f:f.write(lib[lib.index("fn require("):])

# Distinct fixture copies for the pure Rust packet observer and the
# native roundtrip driver. Neither changes the linked Rust library.
for stem in ["source","ports"]:
    text=(out/(stem+".rs")).read_text().replace(".validate()",".observed_schema()")
    if stem=="source":
        text=text.replace(".validate(",".observed_page(")
    else:
        text=text.replace("let position = COLLECTION.position(&row).unwrap();",
            """let position = COLLECTION.position(&row).unwrap();
        super::position(&SCHEMA,&row,&prefix,&position);""")
    (out/(stem+"_observed.rs")).write_text(text)
