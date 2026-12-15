shutil.copyfile(adapter/"metadata.rs",src/"tree_meta.rs")
lib.write_text(lib.read_text()+"\nmod tree_meta;\n")
col="ast/collections"
vn="ast/vnext"
constant(col,"collections","COMPOSITE_KEY")
constant(vn,"vnext","STYLE_LIST_ATTR")
# Rust's borrowed static results require static storage. The bytes and order
# come only from K ROM. Call the K selector for each runtime query.
def static_query(file,method,routine,table,idx,offset=0,tail=False):
    entries=table.split("\0")[:-1]
    vals=json.dumps(entries)
    code=f"""let values:&[&str]=&{vals};
    let mut dst=[0;256];
    let n=tree_ffi::cs_{routine}({idx},&mut dst).unwrap() as usize;
    let i=values.iter().position(|s| s.as_bytes()==&dst[..n]).unwrap();
    """
    if tail:code+="let words:&[&[&str]]=&["+",".join("&"+json.dumps(s.split()) for s in entries)+"]; words[i]"
    else:code+="values[i]"
    body(file,method,code,occurrence=offset)
for file in [col,vn]:
    p=src/(file+".rs")
    p.write_text(p.read_text().replace("pub const fn ","pub fn "))
for method,name in [("word","WORDS"),("tail","TAILS"),("example","EXAMPLES")]:
    static_query(col,method,"collection_form_"+method,rom("collections","TREE_COLLECTION_"+name),"self as u32",tail=method=="tail")
for method in ("word","example"):
    static_query(col,method,"source_form_"+method,rom("collections","TREE_SOURCE_"+method.upper()),"self as u32",1)
replace("parser/collections","const TUPLE: &str = CollectionForm::CompositeKey.word();","const TUPLE: &str = "+json.dumps(rom("collections","TREE_COLLECTION_WORDS").split("\0")[0])+";")
forms=["CompositeKey","ServedOrder","MappedField","AccountPartition"]
replace(col,"&[$(Self::$form),*]","&["+','.join("Self::"+forms[i] for i in rom("collections","COLLECTION_FORM_ALL").encode())+"]")
body(col,"forms","""use crate::tree_meta::handle;
    let mut ids=[0;4];
    let count=tree_ffi::cs_collection_decl_forms(handle(self.second_key.is_some()),self.order_served,u32::try_from(self.field_paths.len()).unwrap(),handle(self.partition.is_some()),&mut ids).unwrap();
    ids[..count as usize].iter().map(|&i|CollectionForm::ALL[i as usize]).collect()""")
for method,field in [("collection_reads","reads"),("collection_writes","writes"),("collections","declarations")]:
    owner="self" if method!="collections" else "&self.names"
    name="name_spans" if method!="collections" else "file"
    arg="id" if method!="collections" else "file"
    loan=f"({owner}).collections.as_deref()"
    value=f"{loan}.map_or(&[][..],|c|&c.{field}[..n as usize])"
    if method=="collection_writes":
        value=f"{loan}.into_iter().flat_map(|c| c.writes.iter()).take(n as usize)"
    body(col,method,f"""let (v,{"id,_" if arg=="id" else "_,file"})=crate::tree_meta::project({owner});
    let n=tree_ffi::cs_{name}_{method}({arg},&v.rows,&v.cells).unwrap();
    {value}""")
outcomes=rom("vnext","TREE_OUTCOMES")
static_query(vn,"as_str","outcome_variant_as_str",outcomes,"self as u32")
body(vn,"from_name","""let i=tree_ffi::cs_outcome_variant_from_name(name.as_bytes()).unwrap();
    [Self::Ok,Self::Pending,Self::Failed,Self::Idle].get(i as usize).copied()""")
for method,var,empty,value in [("bindings","bindings","&[]","values"),("variant_name","variant","None","Some(values)")]:
    body(vn,method,f"""let tag=match self {{
        Self::Variant{{..}}=>0, Self::StrLits(_) => 1, Self::Wildcard => 2,
    }};
    if tree_ffi::cs_match_pattern_{method}(tag,0).unwrap()==u32::MAX {{ return {empty}; }}
    let Self::Variant{{{var}:values,..}}=self else {{unreachable!()}};
    {value}""")
body(vn,"describe","""let (tag,a,b,c)=crate::tree_meta::refinement_args(self);
    let mut dst=vec![0;a.len()+b.len()+c.len()+32];
    let n=tree_ffi::cs_refinement_target_describe(tag,a.as_bytes(),b.as_bytes(),c.as_bytes(),&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()""")
fields="prop_defaults enum_vocabs refinements fragments named_slots chrome asserts assert_scenarios previews app holes api_aliases source_shapes data_decls route_static_pages".split()
merge=[]
for i,f in enumerate(fields):
    op="list" if i in [2,6,7,8,10,13] else "map"
    method="app(" if i==9 else f"{op}({i},"
    merge.append(f"crate::tree_meta::{method}&mut self.{f},other.{f});")
body(vn,"extend","\n".join(merge))
body(vn,"vnext(","""let (v,id,_)=crate::tree_meta::project(self);
    crate::tree_meta::vnext(self,tree_ffi::cs_name_spans_vnext(id,&v.rows,&v.cells).unwrap())""")
body(vn,"vnext_mut","""let mut fields=[0;15];
    let i=tree_ffi::cs_name_spans_vnext_mut(crate::tree_meta::handle(self.vnext.is_some()),1,0,&mut fields).unwrap();
    if i==1 { self.vnext=Some(Box::default()); }
    self.vnext.as_deref_mut().unwrap()""")
body(vn,"clear_vnext","if tree_ffi::cs_tree_clear_vnext().unwrap()==u32::MAX {self.vnext=None;}")
body(vn,"vnext(","""let (v,_,file)=crate::tree_meta::project(&self.names);
    crate::tree_meta::vnext(&self.names,tree_ffi::cs_file_vnext(file,&v.rows,&v.cells).unwrap())""",occurrence=1)
for i,name in [(6,"asserts"),(7,"assert_scenarios"),(8,"previews"),(9,"app_decl"),(10,"typed_holes"),(13,"data_decls")]:
    value=f"self.names.vnext.as_deref().map_or(&[][..],|m|&m.{fields[i]}[..n as usize])"
    if i==9:value="(n!=u32::MAX).then(||self.names.vnext.as_deref().unwrap().app.as_ref().unwrap())"
    body(vn,name,f"""let (v,_,id)=crate::tree_meta::project(&self.names);
        let n=tree_ffi::cs_file_{name}(id,&v.rows,&v.cells).unwrap();
        {value}""")
body(vn,"prop_default","""let values=&self.vnext()?.prop_defaults;
    let (k,e)=crate::tree_meta::pair_keys(values.keys().map(|(a,b)|(a.as_str(),b.as_str())));
    let i=tree_ffi::cs_file_prop_default(&k,&e,component.as_bytes(),prop.as_bytes()).unwrap();
    values.values().nth(i as usize)""")
body(vn,"route_static_pages","""let values=&self.vnext()?.route_static_pages;
    let (k,e)=crate::tree_meta::pair_keys(values.keys().map(|s|(s.as_str(),"")));
    let i=tree_ffi::cs_file_route_static_pages(&k,&e,route_name.as_bytes()).unwrap();
    values.values().nth(i as usize).map(Vec::as_slice)""")
body(col,"visit_spans","""let tag=match self {
        Self::Bare(_)=>0,Self::Quoted(_)=>1,Self::Number(_)=>2,
    };
    assert_eq!(tree_ffi::cs_source_word_visit_spans(tag).unwrap(),0);""")
