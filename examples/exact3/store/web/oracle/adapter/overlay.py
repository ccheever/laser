"""Install forwarding bodies only in the scratch workspace."""
from pathlib import Path
import re
import shutil

here = Path(__file__).parent


def replace(text, name, body, index=0):
    # All selected Rust functions close at their declaration indent.
    pattern = r"(?m)^( *)(?:pub(?:\(\w+\))? )?fn " + name + r"(?=[<(])[^{}]+\{"
    m = list(re.finditer(pattern,text))[index]
    end = text.index("\n"+m[1]+"}",m.end())
    return text[:m.end()]+"\n"+body+"\n"+text[end:]


def forward(text, entries):
    for name, body in entries.items():
        text = replace(text, name, body)
    return text


def change_format(src):
    path = src/"format.rs"
    text = "use crate::k;\n"+path.read_text()
    text = forward(text,{
        "header": """let mut dst=vec![0;16];
            assert!(k::sw_header(kind, &mut dst).unwrap());
            dst""",
        "kind": "k::outcome(k::sw_kind(bytes).unwrap())",
        "word": """let mut dst=[0;N];
            k::sw_word(bytes,at as u64,&mut dst).unwrap().then_some(dst)""",
        "file_error": """let (status,reason)=match error{
            FileRefusal::NotFound=>(1,String::new()),
            FileRefusal::ShortRead=>(2,String::new()),
            FileRefusal::NoSpace=>(3,String::new()),
            FileRefusal::Host(reason)=>(4,reason),
            FileRefusal::AccessDenied(reason)=>(5,reason),
        };
        match k::sw_file_error(status).unwrap(){
            6=>Refusal::Full,
            7=>Refusal::HostFailure(reason),
            8=>Refusal::AccessDenied(reason),
            13=>damage("required file bytes are missing"),
            _=>unreachable!()
        }""",
        "boundary": """match k::sw_boundary(offset).unwrap() {
            u64::MAX => Err(Refusal::Full),
            n => Ok(n)
        }""",
        "entry_header": """let mut dst=[0;ENTRY_HEADER];
            assert!(k::sw_entry_header(key.len() as u32, value.map_or(0, |v| v.len() as u32),
                value.is_none(), &mut dst).unwrap());
            dst""",
        "encode_entry": """let pos=out.len();
            out.resize(pos+ENTRY_HEADER+key.len()+value.map_or(0,|v| v.len()),0);
            let n=k::sw_encode_entry(key,value.unwrap_or_default(),value.is_none(),&mut out[pos..]).unwrap();
            assert_eq!(n as usize, out.len()-pos);""",
        "decode_entry": """let mut f=[0;2];
            let n=k::sw_decode_entry(bytes,&mut f).unwrap() as usize;
            if n==0 {return None;}
            let key_end=ENTRY_HEADER+f[0] as usize;
            let key=&bytes[ENTRY_HEADER..key_end];
            let value=(f[1]!=u32::MAX).then(|| &bytes[key_end..n]);
            *bytes=&bytes[n..];
            Some((key,value))""",
        "finish":"k::sw_finish(self.0).unwrap()",
        "corrupt":"""let Self::Tables(t)=self else{unreachable!()};
            assert!(k::sw_corrupt(t.as_flattened_mut(),table as u32,index as u32).unwrap());""",
        "work":"""#[cfg(unix)]
            return READ_BYTES.with(|c|{
                let mut m=c.get().map(|n|n as u64);
                let n=k::sw_read_work(form as u32,bytes as u64,&mut m).unwrap();
                c.set(m.map(|v|v as usize));
                n
            });
            #[cfg(not(unix))]
            k::sw_read_work(form as u32,bytes as u64,&mut [0;3]).unwrap()""",
        "new": """let mut t=Box::new([[0;256];16]);
            assert!(k::sw_wide_new(t.as_flattened_mut()).unwrap());
            Self::Tables(t)""",
        "extend": """#[cfg(feature="observe")]
            let _span=scalar_span(bytes.len());
            let start=out.len();
            out.resize(start+bytes.len(),0);
            self.0=!u32::try_from(k::sw_extend(!self.0,bytes,&mut out[start..]).unwrap()).unwrap();""",
    })
    text=replace(text,"update", """#[cfg(feature="observe")]
        let _span=scalar_span(bytes.len());
        self.0=!k::sw_checksum(!self.0,bytes).unwrap();""",1)
    start=text.index("        let (words, tail)")
    end=text.index("        sum.update(tail);",start)+len("        sum.update(tail);")
    text=text[:start]+"""sum.0=!k::sw_wide_update(tables.as_flattened(),!sum.0,bytes).unwrap();
        #[cfg(feature="observe")]
        drop(span);"""+text[end:]
    path.write_text(text)
    path=src/"format/native.rs"
    text=replace(path.read_text(),"checksum","""parts.iter().fold(0,|c,p|crate::k::sw_checksum(c,p).unwrap())""")
    text=replace(text,"crc32_instructions","""let selected=available();
        if crate::k::sw_ieee_instructions(cfg!(target_arch="aarch64"),selected.is_some()).unwrap(){
            selected
        }else{None}""")
    path.write_text(text)


def change_native(src):
    path=src/"native/mod.rs"
    text=path.read_text()+"\nuse crate::k;\n"
    text=forward(text,{
        "header":"""let mut b=vec![0;16];
            assert!(k::sw_native_header(kind,&mut b).unwrap());
            b""",
        "change_header":"k::outcome(k::sw_change_header(bytes,from,to).unwrap())",
        "header_version":"u16::try_from(k::sw_header_version(b).unwrap()).ok()",
        "crc32_eight":"!k::sw_crc_eight(!c,bytes).unwrap()",
        "take_crc32_bytes":"""CRC32_BYTES.with(|c|{
            let mut m=[c.get()];
            let n=k::sw_take_crc32_bytes(&mut m).unwrap();
            c.set(m[0]);
            n
        })""",
        "crc32":"""#[cfg(any(test,feature="observe"))]
            return CRC32_BYTES.with(|c|{
                let mut m=[c.get()];
                let sum=parts.iter().fold(0,|s,p|k::sw_metered(s,p,&mut m).unwrap());
                c.set(m[0]);
                sum
            });
            #[cfg(not(any(test,feature="observe")))]
            parts.iter().fold(0,|c,p|k::sw_crc_eight(c,p).unwrap())""",
        "selector_bytes":"""let mut dst=vec![0;64];
            assert!(k::sw_selector_bytes(s.partition as u64,(s.partition>>64) as u64,s.store as u64,(s.store>>64) as u64,&mut dst).unwrap());
            dst""",
        "read_selector":"""let mut f=[0;4];
            k::outcome(k::sw_read_selector(b,&mut f).unwrap())?;
            Ok(Selector{partition:k::join(f[0],f[1]),store:k::join(f[2],f[3])})""",
        "run_header":"""let mut dst=vec![0;64];
            assert!(k::sw_run_header(store as u64,(store>>64) as u64,id,values,&mut dst).unwrap());
            dst""",
        "run_file":"k::outcome(k::sw_run_file(b,store as u64,(store>>64) as u64,id,values).unwrap()).map(drop)",
        "manifest_logs":"""let mut dst=vec![0;184];
            k::sw_manifest_logs(b,logs[0],logs[1],first,&mut dst).unwrap().then_some(dst)""",
        "manifest_with":"""let mut dst=vec![0;184];
            k::sw_manifest_with(b,logs[0],logs[1],first,epoch,next,&mut dst).unwrap().then_some(dst)""",
        "manifest_shown":"""let mut dst=vec![0;184];
            k::sw_manifest_shown(generation,epoch,next,logs[0],logs[1],&mut dst).unwrap().then_some(dst)""",
        "manifest_files":"""let mut f=[0;12];
            k::outcome(k::sw_manifest_files(b,&mut f).unwrap())?;
            Ok((f[0], f[6..6+f[5] as usize].iter().map(|&n|n as u32).collect(),
                [f[3] as u32, f[4] as u32], f[1], f[2] as u32))""",
    })
    text=forward(text,{
        "log_name":"""let mut name=[0;11];
            let n=k::sw_log_name(self.files[i],&mut name).unwrap();
            String::from_utf8(name[..n as usize].to_vec()).unwrap()""",
        "slot_bytes":"""let mut dst=vec![0;UNIT];
            assert!(k::sw_slot_bytes(&slot_fields(s),head,&mut dst).unwrap());
            dst""",
        "layout_slot_bytes":"""let mut dst=vec![0;UNIT];
            let held:Vec<_>=layout.list.files().map(|f| f.number).collect();
            assert!(k::sw_layout_slot_bytes(&slot_fields(s),head,&layout_loan(layout),&held,
                !layout.list.levels.is_empty(),&mut dst).unwrap());
            dst""",
        "fits":"k::sw_fits(layout.files.len() as u64,layout.list.count as u64,layout.list.root.is_some()).unwrap()",
        "read_layout":"decode_layout(b,false)",
        "head_layout":"decode_layout(b,true)",
        "read_slot":"""let mut fields=[0;25];
            k::sw_read_slot(b,head,&mut fields).unwrap().then(||as_slot(&fields))""",
        "read_head":"""let mut fields=[0;25];
            k::sw_read_head(b,store as u64,(store>>64) as u64,&mut fields).unwrap().then(||as_slot(&fields))""",
        "slots_length":"k::outcome(k::sw_slots_length(length).unwrap()).map(drop)",
        "slots_version":"k::outcome(k::sw_slots_version(b).unwrap()).map(drop)",
        "validate_epoch":"k::outcome(k::sw_validate_epoch(epoch).unwrap()).map(drop)",
        "read_slots_by":"decode_slots(b,store,rule)",
    })
    for name,args in {
        "selector_bytes":"1,&[]", "run_header":"1,&[]",
        "slot_bytes":"2,&[]", "layout_slot_bytes":"2,&[]",
        "read_selector":"3,b", "run_file":"4,b",
        "read_slot":"if head{6}else{5},b", "read_head":"6,b",
        "read_slots_by":"7,b"
    }.items():
        pattern=r"(?m)^(pub fn "+name+r"\([^{}]+\{)"
        text,n=re.subn(pattern,lambda m:m[1]+"\n    meter("+args+");",text)
        assert n==1,name
    text=replace(text,"crc32","parts.iter().fold(0,|c,p|k::sw_crc32(c,p).unwrap())",1)
    path.write_text(text+"\n"+(here/"slot.rs").read_text())


def change_journal(src):
    path=src/"manifest.rs"
    text=path.read_text()
    # Leave only the public projections and two host shims.
    text=text[:text.index("/// Where a slot")] + text[text.index("pub(crate) fn latest("):]
    text=forward(text,{
        "runs":"run_indices(self)",
        "destroyed":"k::sw_manifest_destroyed(self.first).unwrap()",
        "names":"k::sw_manifest_names(&loan(self),file).unwrap()",
        "latest":"""#[cfg(test)]
            let rule=match defect {
                Defect::ReservedRunsTorn=>1, Defect::LaterHeaderTorn=>2, _=>0
            };
            #[cfg(not(test))]
            let rule=0;
            requests(files,rule)""",
        "write":"""let mut b=[0;MAX_BYTES];
            assert!(k::sw_manifest_write(&loan(manifest),&mut b).unwrap());
            crate::write_span!(Write,b.len(),files.write(slot,0,&b)).map_err(file_error)""",
    })
    path.write_text(text+"\n"+(here/"journal.rs").read_text())


def change_log(src):
    path=src/"log.rs"
    text=path.read_text()
    text=text[:text.index("struct Frame {")] + text[text.index("/// The bytes one replay"):]
    text=text[:text.index("struct Reader<")]+text[text.index("pub(crate) fn validate("):]
    text=forward(text,{
        "validate":"""scan_log(files,file,head,#[cfg(test)] defect)""",
        "head":"open_head(files,file,reserved)",
        "initialize":"new_log(files,file,epoch,number)",
        "framed_length":"k::sw_framed_length(start,bytes as u64).unwrap() as usize",
        "measure":"sized(batch)",
        "encode":"encoded(batch,log,number)",
        "repair":"""#[cfg(test)]
            let rule = match defect {
                super::checks::Defect::UncertifiedEmptyLog => 1,
                super::checks::Defect::HideFullRepair => 2,
                super::checks::Defect::StaleOpenThrough => 3,
                _ => 0
            };
            #[cfg(not(test))]
            let rule=0;
            certify(files,file,extent,keep,log,rule)""",
    })
    path.write_text(text+"\n"+(here/"log.rs").read_text())


def change_plan(src):
    path=src/"native/parts/mod.rs"
    text=forward(path.read_text(),{
        "default":"""let mut limits=[0;2];
            assert!(crate::k::sw_limits(&mut limits).unwrap());
            Self{cap:limits[0], floor:limits[1]}""",
        "new":"""let mut ends=vec![0;starts.len()];
            let mut all=Vec::new();
            for (i,key) in starts.into_iter().enumerate(){
                let size=crate::k::sw_family_end(all.len() as u32,key.len() as u32).unwrap();
                all.resize(usize::try_from(u32::try_from(size).unwrap()).unwrap(),0);
                assert!(crate::k::sw_family_store(&mut ends,&mut all,i as u32,&key,cfg!(debug_assertions)).unwrap());
            }
            Self(ends,all)""",
        "of":"crate::k::sw_family_of(&self.0,&self.1,key).unwrap() as usize",
    })
    text=text.replace("pub struct Families(Vec<Vec<u8>>);","pub struct Families(Vec<u32>,Vec<u8>);")
    path.write_text(text)
    path=src/"native/parts/cut.rs"
    path.write_text(path.read_text().split("/// A part of the output that is not yet released.")[0]+(here/"cut.rs").read_text())
    path=src/"native/parts/plan.rs"
    path.write_text(path.read_text().split("enum Item {")[0]+(here/"plan.rs").read_text())


def change_table(src):
    path=src/"native/parts/table.rs"
    text=path.read_text().split("struct Reader<'a>")[0]
    text=text[:text.index("    /// Entries into as few pages")]+text[text.index("}\n\n/// A range keeps"):]
    text=forward(text,{
        "add":"""let mut sums=self.words();
            assert!(k::sw_table_add(&mut sums,&other.words(),false).unwrap());
            *self=sums_from(&sums);""",
        "written":"decode(page,sum)",
        "check_level":"""if k::sw_table_level(self.level.into(),expected.map_or(u32::MAX,u32::from)).unwrap(){
                Ok(())
            }else{Err(damage("a part table child has an invalid level"))}""",
        "leaves":"""self.emit(0,parts.iter().map(|p|{
            let at=Ref{file:p.file,offset:p.offset,checksum:p.checksum};
            (p.first.as_slice(),p.last.as_slice(),fields(&p.first,&p.last,at,Sums::of(p),p.named))
        }))""",
        "inner":"""self.emit(level,children.iter().map(|c|
            (c.key.as_slice(),&[][..],fields(&c.key,&[],c.at,c.sums,0))))""",
        "starting_child":"start(children.len(),bound,reverse,true,|i|&children[i].key)",
        "starting_part":"start(parts.len(),bound,reverse,false,|i|if reverse{&parts[i].first}else{&parts[i].last})",
    })
    text=text.replace("if page[PAGE - 4..] != sum.to_le_bytes() || sum != at.checksum {",
                      "if !k::sw_table_check(page,sum,at.checksum).unwrap(){")
    text=text[:text.index("/// A range keeps")]+text[text.index("fn starting_child("):]
    text=forward(text,{
        "matches":"""if k::sw_tree_matches(self.sum,at.checksum).unwrap(){Ok(())}else{Err(bad_checksum())}""",
        "push_children":"""if let Node::Inner(children)=&self.node {
            for i in 0..children.len(){
                let j=k::sw_tree_push(i as u32,children.len() as u32,self.level.into()).unwrap();
                stack.push((children[j as usize].at,self.level.checked_sub(1)));
            }
        }""",
        "bytes":"""let (cap,width,keys)=match &self.node{
            Node::Leaf(parts)=>(parts.capacity(),size_of::<Part>(),parts.iter().map(|p|p.first.capacity()+p.last.capacity()).sum::<usize>()),
            Node::Inner(list)=>(list.capacity(),size_of::<Child>(),list.iter().map(|p|p.key.capacity()).sum::<usize>())
        };
        k::sw_tree_resident(size_of::<Self>() as u64,size_of::<usize>() as u64,cap as u64,width as u64,keys as u64).unwrap() as usize""",
        "rewrite":"""let (mut level,mut pages)=match root{
                None=>(0,self.leaves(insert.to_vec())?),
                Some(r)=>self.edit(r,None,remove,insert)?
            };
            loop{
                match k::sw_tree_raise(level.into(),pages.len() as u32).unwrap(){
                    u32::MAX=>return Ok(None),
                    0=>return Ok(Some(pages[0].at)),
                    n=>{level=n as u8; pages=self.inner(level,pages)?;}
                }
            }""",
        "edit":"""let page=self.checked_level(at,expected)?;
            match &page.node{
                Node::Leaf(parts)=>Ok((0,self.leaves(merge_leaf(parts,remove,insert)?)?)),
                Node::Inner(list)=>{
                    let children=self.edit_children(list,page.level,remove,insert)?;
                    Ok((page.level,self.inner(page.level,children)?))
                }
            }""",
        "lookup":"self.find(root,key)",
        "parts":"""let mut walk=Walk::new(root);
            let mut out=Vec::new();
            while let Some(p)=walk.next(&mut self.pages,Bound::Unbounded,false)?{out.push(p);}
            Ok(out)""",
        "pages":"""let mut out=Vec::new();
            Walk::new(root).drive(&mut self.pages,Bound::Unbounded,true,Some(&mut out),None)?;
            Ok(out)""",
        "reaches":"""if k::sw_tree_visit_file(self.moving.map_or(u64::MAX,u64::from),at.file).unwrap()==0{return Ok(false)}
            let mut walk=Walk::new(at);
            walk.state[3]=expected.map_or(u32::MAX,u32::from);
            Ok(walk.drive(&mut self.pages,Bound::Unbounded,false,None,self.moving)?.1)""",
        "groups_at":"""let page=self.checked_level(at,expected)?;
            match &page.node{
                Node::Leaf(parts)=>visit_groups(None,parts,keys,|i,group|visit(&mut self.pages,&parts[i],group)),
                Node::Inner(children)=>visit_groups(Some(children),&[],keys,|i,group|self.groups_at(children[i].at,page.level.checked_sub(1),group,visit))
            }""",
    })
    text=replace(text,"groups","visit_groups(None,parts,keys,|i,group|visit(&parts[i],group))",1)
    path.write_text(text+"\n"+(here/"table.rs").read_text()+"\n"+(here/"tree.rs").read_text())


def change_group(src):
    path=src/"native/group.rs"
    text=path.read_text()
    text=text[:text.index("#[derive(Clone, Debug)]\npub struct Group")]+text[text.index("/// One of the engine's logs"):]
    text=text[:text.index("    fn new(p: &Packet)")]+text[text.index("    /// An empty segment"):]
    text=text[:text.index("#[derive(Clone)]\nstruct Packet")]+text[text.index("/// The chain as the design"):]
    text=text[:text.index("/// A group read at a place")]+text[text.index('#[cfg(test)]\n#[path = "group_tests.rs"]'):]
    text=forward(text,{
        "log_first":"""let mut b=vec![0;UNIT];
            assert!(k::sw_log_first(store as u64,(store>>64)as u64,file,&mut b).unwrap());
            group_meter(4,b.len() as u64);
            b""",
        "log_view":"""group_meter(4,b.len() as u64);
            k::outcome(k::sw_log_view(b,store as u64,(store>>64)as u64,file).unwrap()).map(drop)""",
        "segment_data":"""let mut dst=vec![0;HOST];
            k::outcome(k::sw_segment_data(number,engine,&mut dst).unwrap())?;
            Ok(dst)""",
        "empty":"""let mut logical=vec![0;UNIT];
            assert!(k::sw_segment_empty(epoch,first,&mut logical).unwrap());
            Ok(Self{number,frame,logical,records:Vec::new(),group_starts:Vec::new()})""",
        "records":"""let mut cursor=[0;3];
            let mut answer=Vec::new();
            while let Some(segment)=self.segments.get(cursor[0] as usize){
                match k::sw_chain_cursor(&mut cursor,self.segments.len() as u32,segment.records.len() as u32).unwrap(){
                    0=>break,
                    1=>continue,
                    2=>answer.push(segment.records[cursor[2] as usize]),
                    _=>unreachable!()
                }
            }
            answer""",
        "epoch":"k::sw_segment_read(&self.logical,false).unwrap()",
        "first":"k::sw_segment_read(&self.logical,true).unwrap()",
    })
    path.write_text(text+"\n"+(here/"group.rs").read_text())


def install(lane,work):
    tree=work/"overlay"
    if not (tree/"Cargo.lock").exists():
        shutil.copytree(lane/"rust",tree,symlinks=True,dirs_exist_ok=True)
    src=tree/"store/web/src"
    shutil.copytree(lane/"rust/store/web/src",src,dirs_exist_ok=True)
    path=src/"lib.rs"
    text=path.read_text()+"\n"+(here/"codec.rs").read_text()
    from adapter.lease import change_directory
    text=change_directory(text,replace,forward)
    from adapter.directory import open_store
    text=open_store(text,forward)
    text=replace(text,"admit", """let runs=options.list_runs;
        #[cfg(test)]
        let runs=if defect==checks::Defect::ListOfSeven && runs==7 {6} else {runs};
        match k::sw_validate_options(options.slice_bytes as u64,runs as u64,options.backpressure_bytes).unwrap(){
            0=>Ok(()),
            1=>Err(Refusal::HostFailure("maintenance slice must be at least 184 bytes".into())),
            2=>Err(Refusal::HostFailure("the list must be four to six runs: format 1 reserves a count of seven".into())),
            3=>Err(Refusal::HostFailure("backpressure must exceed the 4 MiB batch limit".into())),
            _=>unreachable!()
        }""")
    path.write_text(text)
    (src.parent/"build.rs").write_text('''fn main() {
        println!("cargo:rustc-link-search=native={}",env!("SW_LIB"));
        println!("cargo:rustc-link-lib=static=web");
        println!("cargo:rerun-if-changed={}/libweb.a",env!("SW_LIB"));
        println!("cargo:rerun-if-changed=src");
    }\n''')
    change_format(src)
    change_native(src)
    change_journal(src)
    change_log(src)
    change_plan(src)
    change_table(src)
    change_group(src)
    from adapter.index import change_run
    change_run(src,forward,replace)
    from adapter.space import change_space
    change_space(src,replace)
    from adapter.policy import change_policy
    change_policy(src,forward)
    from adapter.reads import change_reads
    change_reads(src,forward)
    from adapter.native_jobs import change_native_jobs
    change_native_jobs(src,forward)
    from adapter.pins import change_pins
    change_pins(src,forward,replace)
    from adapter.blocks import change_blocks
    change_blocks(src,forward,replace)
    from adapter.values import change_values
    change_values(src,forward,replace)
    from adapter.walk import change_walk
    change_walk(src,forward,replace)
    from adapter.observe import change_observe
    change_observe(src,forward,replace)
    from adapter.file_list import change_list
    change_list(src,forward,replace)
    from adapter.reclaim import change_clean
    change_clean(src,forward,replace)
    from adapter.movement import change_movement
    change_movement(src,forward,replace)
    shutil.copyfile(here/"rows.rs",src/"rows.rs")
    return tree
