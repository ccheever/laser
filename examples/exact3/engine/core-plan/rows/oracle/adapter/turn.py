def splice(s,a,b,new):
    start=s.index(a)
    return s[:start]+new+'\n'+s[s.index(b,start+1):]

def turn(s,body,replace):
    from pathlib import Path
    s+=Path(__file__).with_name('walk.rs').read_text()
    s=body(s,'find','walk_slots(turn,parent,slots,Some(path),&mut Vec::new())')
    s=body(s,'subtree','walk_slots(turn,id,&[id],None,out);')
    s=body(s,'reads_index','''let mut found=false;
    p.each_code(&mut |c| found |= abi::cp_rows_reads_index(p.code(c)).unwrap());
    found''')
    s=body(s,'prefix','''let mut dst=vec![0;path.len()+identity.len()+12];
    let len=abi::cp_rows_address(path.as_bytes(),identity.as_bytes(),&mut dst).unwrap();
    assert!(len>0);
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()''')
    s=body(s,"owner<'a>",'''let span=abi::cp_rows_owner(path.as_bytes(),address.as_bytes()).unwrap();
    if span==0 {return None}
    let start=(span>>32) as usize;
    Some(&address[start..start+span as u32 as usize])''')
    s=body(s,'identical','''fn view(v:&Value)->(u32,u64,&[u8]){
        match v {
            Value::Number(x)=>(0,x.to_bits(),&[]),
            Value::Bool(x)=>(1,u64::from(*x),&[]),
            Value::HeapStr(_)=>(2,v.str_identity().unwrap(),&[]),
            Value::InlineStr(_)=>(3,0,v.as_str().unwrap().as_bytes()),
            Value::Unit=>(4,0,&[]),
            Value::Option(None)=>(5,0,&[]),
            Value::Option(Some(x))=>(6,alloc::rc::Rc::as_ptr(x) as usize as u64,&[]),
            Value::List(x)=>(7,x.addr() as u64,&[]),
            Value::Record(x)=>(8,x.addr() as u64,&[]),
        }
    }
    let (a,l,x)=view(a);
    let (b,r,y)=view(b);
    abi::cp_rows_identical(a,b,l,r,x,y).unwrap()''')
    s=splice(s,'fn charge(total:', '/// Run `f`','')
    s=replace(s,'let mut widths: Option<Option<usize>> = None;', 'let mut metadata=[0,u32::MAX as u64,0,0];')
    s=splice(s,'            rows.bytes = charge','            nodes.extend(r.nodes);','''            let width=r.nodes.len();
            if abi::cp_rows_whole(keyed.identity.as_bytes(),width as u32,r.bytes as u64,&mut metadata).unwrap()!=0 {
                return Err(Trap::ValueTooLarge{pc:0}.at(exact_core_eval::ReadSite::Region(region)));
            }
            rows.bytes=metadata[0] as usize;''')
    s=replace(s,"rows.duplicates |= keyed.identity.starts_with('d');","rows.duplicates=metadata[2]!=0;")
    s=replace(s,'rows.width = widths.flatten();','rows.width=(metadata[1]!=u32::MAX as u64).then_some(metadata[1] as usize);')
    s=replace(s,'let width = widths.or(self.width).unwrap_or(0);','let width=abi::cp_rows_placed(self.width.map_or(u32::MAX,|i|i as u32),widths.map_or(u32::MAX,|i|i as u32),u32::MAX).unwrap() as usize;')
    s=replace(s,'self.subject.contains(c) || self.readers.contains(*c) || self.inner.contains(*c)','abi::cp_rows_reads_any(self.subject.contains(c),self.readers.contains(*c),self.inner.contains(*c)).unwrap()')
    s=replace(s,'if !subject_changed || items.is_some() {','''let route=abi::cp_rows_turn(width as u32,self.kept.len() as u32,dirty.len() as u32,
            inner.len() as u32,writes.len() as u32,program.hook.is_some(),subject_changed,items.is_some(),all_readers_dirty).unwrap();
        if route==0 {return Ok(None);}
        if route!=3 {''')
    s=splice(s,'            if !subject_changed\n','                if let Ok(forest)','            if route==2 {')
    s=replace(s,'if item.is_some() || dirty.contains(id) {','if abi::cp_rows_render(true,dirty.contains(id),false,false,item.is_none(),inner.contains_key(id)).unwrap()==2 {')
    s=replace(s,'''dirty.contains(keyed.identity.as_str())
                                || !equivalent(&self.kept[old_idx].item, &keyed.item)''','''abi::cp_rows_render(true,dirty.contains(keyed.identity.as_str()),false,false,
                                equivalent(&self.kept[old_idx].item,&keyed.item),false).unwrap()==2''')
    s=replace(s,'''if dirty.contains(keyed.identity.as_str())
                            || !equivalent(&kept.item, &keyed.item)''','''if abi::cp_rows_render(true,dirty.contains(keyed.identity.as_str()),false,false,
                            equivalent(&kept.item,&keyed.item),false).unwrap()==2''')
    s=body(s,'charged','''let mut old=Vec::new();
        let mut fresh=Vec::new();
        for (id,new) in &patch.kept {
            old.push(self.get(id).map_or(0,|k|k.bytes as u64));
            fresh.push(new.as_ref().map_or(0,|k|k.bytes as u64));
        }
        fresh.extend(inserted.iter().map(|(_,k)|k.bytes as u64));
        for (id,k,nested) in &patch.nested {
            old.push(self.kept[self.at.indexed(id)].nested[*k].rows.bytes as u64);
            fresh.push(nested.bytes as u64);
        }
        let mut result=[0];
        match abi::cp_rows_recharge(self.bytes as u64,self.limit as u64,&old,&fresh,&mut result).unwrap(){
            0=>{patch.bytes=result[0] as usize;Ok(())},
            1=>Err(CoreFault::IntegerOverflow.into()),
            2=>Err(Trap::ValueTooLarge{pc:0}.at(exact_core_eval::ReadSite::Region(self.region)).into()),
            _=>unreachable!()
        }''')
    s=splice(s,'        let survivors: Vec<Option<usize>>','        for (j, kept) in self.kept.iter().enumerate()', '''        let survivors:Vec<_>=items.iter().map(|k|self.at.get(&k.identity).map_or(u32::MAX,|i|i as u32)).collect();
        let mut kept_old=vec![0;self.kept.len()];
        let mut steady=vec![0;items.len()];
        let mut moves=vec![0;items.len()*3];
        let mut n=[0];
        assert_eq!(abi::cp_rows_structure(&survivors,&mut kept_old,&mut steady,&mut moves,&mut n).unwrap(),0);
        let (mut edits,mut placed)=(Vec::new(),Vec::new());''')
    s=replace(s,'if !kept_old[j] {','if kept_old[j]==0 {')
    s=replace(s,'                len -= 1;','')
    s=splice(s,'        let steady = increasing','        patch.order = Some(','''        for m in moves[..n[0] as usize*3].chunks_exact(3){
            let id=self.kept[m[0] as usize].slots[0];
            edits.push(Placed::Move{id,to:m[1]});
            placed.push((m[2] as usize,Placed::Move{id,to:m[2]}));
        }''')
    return splice(s,'/// For each entry, whether','#[cfg(test)]\npub(super) fn subtree_size','')

def remade(s,body,replace):
    s=body(s,'slots_under','subtree(turn,id,out)')
    s=body(s,'placed_under','nested_placed(turn,parent,slots,nested)')
    s=body(s,'address','prefix(&self.path,identity)')
    s=body(s,'recharge','self.charged(patch,&[])')
    s=replace(s,'if writes.is_empty() && !n.rows.reads_any(changed.iter()) {','if abi::cp_rows_turn_nested(!writes.is_empty(),n.rows.reads_any(changed.iter()),n.parent.is_some(),true,true).unwrap()==0 {')
    s=replace(s,'if r.nodes.len() != kept.slots.len() || !kept.slots.iter().zip(&r.nodes).all(same) {','''let keys: Vec<_>=kept.slots.iter().zip(&r.nodes).map(|p|u8::from(same(p))).collect();
            if !abi::cp_rows_remake(kept.slots.len() as u32,r.nodes.len() as u32,&keys).unwrap() {''')
    s=splice(s,'        let k = kept.nested.iter().position','        Some((&kept.nested[k].rows, turned))','''        let paths: Vec<_>=kept.nested.iter().map(|n|u32::from(n.rows.path==path)).collect();
        let matches: Vec<_>=patch.iter().flat_map(|p|p.nested.iter()).map(|(id,k,_)|if id==identity{*k as u32}else{u32::MAX}).collect();
        let result=abi::cp_rows_kept_under(fresh.is_some(),true,&paths,&matches).unwrap();
        let k=(result as u32).checked_sub(1)? as usize;
        let turned=(result>>32).checked_sub(1).map(|i|&patch.unwrap().nested[i as usize].2);''')
    s=splice(s,'            let tail = site.strip_prefix','        };','            abi::cp_rows_under(address.as_bytes(),site.as_bytes(),47).unwrap()')
    s=splice(s,'            let mut held = None;', '            match held {','''            let children:Vec<_>=kept.iter().flat_map(|k|k.nested.iter()).map(|n|u8::from(
                abi::cp_rows_under(n.rows.path.as_bytes(),site.as_bytes(),58).unwrap())).collect();
            let held=abi::cp_rows_remake_at(true,!stays,&children).unwrap().checked_sub(2).map(|v|v as usize);''')
    return s

def install(s,body,replace):
    s=splice(s,'        if patch.kept.is_empty()', '            return;', '''        if !abi::cp_rows_stage(patch.kept.len() as u32,patch.nested.len() as u32,patch.order.is_some(),
              patch.runs.is_some(),patch.replaced.len() as u32,patch.dropped.len() as u32,!patch.live.is_empty()).unwrap() {''')
    s=splice(s,'            if before == after {','        };','''            let a:Vec<_>=before.iter().map(|&i|u32::try_from(i).unwrap()).collect();
            let b:Vec<_>=after.iter().map(|&i|u32::try_from(i).unwrap()).collect();
            let mut changes=vec![0;a.len()+b.len()];
            let n=abi::cp_rows_subscriptions(&a,&b,&mut changes).unwrap().checked_sub(1).unwrap();
            for &word in &changes[..n as usize] {
                slot.get_or_insert_with(||base.clone()).change(word as u32 as usize,id,word>>32!=0);
            }''')
    s=splice(s,'        let source = |position:', '        let moved = |sources:', '''        let source_for=|old:Option<usize>,fresh:Option<&usize>| {
            let code=abi::cp_rows_source(old.map_or(u32::MAX,|i|i as u32),fresh.map_or(u32::MAX,|&i|i as u32)).unwrap().checked_sub(1).unwrap();
            if code>>32==0 {Source::Kept(code as usize)}else{Source::Patch(code as u32 as usize)}
        };
        let source=|i:usize|source_for(Some(i),entries.get(self.kept[i].identity.as_str()));''')
    s=splice(s,'                .map(|id| match entries.get','                .collect();','                .map(|id|source_for(self.at.get(id),entries.get(id.as_str())))')
    s=replace(s,'        let moves = if runs.runs == [(0, 0, old)] {','''        let mut info=[0;2];
        assert_eq!(abi::cp_rows_prepare_install(false,true,old as u32,self.kept.capacity() as u32,new as u32,runs.inserted.len() as u32,&runs::triples(&runs.runs),&mut info).unwrap(),0);
        let moves = if info[0]==1 || info[1]>new as u64 {''')
    s=replace(s,'if self.kept.capacity() >= new {','if info[0]==1 {')
    s=replace(s,'moved(sources.collect(), 2 * old)','moved(sources.collect(), info[1] as usize)')
    s=replace(s,'runs.inserted.is_empty() && runs.runs == [(0, 0, new)] && new <= old','info[0]==2')
    s=splice(s,'                self.duplicates = duplicates;', '            }\n        }\n        if let Some(subject)', '''                let info=abi::cp_rows_install(1,self.kept.len() as u32,self.width.map_or(u32::MAX,|v|v as u32),self.duplicates,duplicates,patch.order.is_some()).unwrap();
                self.width=(info as u32!=u32::MAX).then_some(info as u32 as usize);
                self.duplicates=info>>32!=0;''')
    return s
