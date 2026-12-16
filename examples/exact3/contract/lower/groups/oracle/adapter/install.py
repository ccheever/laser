from pathlib import Path
import shutil,re,os,hashlib
here=Path(__file__).parent
# Each entry is the projection, its reference answer and the ABI conversion.
entries={}
def add(module,name,op,project,expected,decode,kind='scalar'):
    entries[(module,name)]=(str(op),project,expected,decode,kind)
def pred(module,name,op,project):
    add(module,name,op,project,'answer as u32','v==1')
pred('cells','sectioned',1,'w.nodes(children);')
pred('cells','rows','if grouped {3}else{2}','w.element(tag,attrs,children);')
pred('row_look','look',4,'w.leaf(11,&a.name);')
add('row_look','yielded',5,'w.node(node);',
    '''match &answer {Some(Node::Element {attrs:kept,..})=>{
    let Node::Element{attrs,..}=node else{unreachable!()};
    let mut b=vec![b'Y'];b.extend(selected(attrs,kept));b},_=>vec![]}''',
    '''if v.is_empty(){None}else{
    let mut result=node.clone();
    let Node::Element{attrs,..}=&mut result else{unreachable!()};
    *attrs=ids(&v[1..]).map(|i|attrs[i].clone()).collect();
    Some(result)}''','bytes')
pred('disabled_look','styled',6,'w.attrs(attrs);')
add('disabled_look','free_reads',7,'w.scope(e,bound);','reads(&w,&out[start..])',
    'out.extend(strings(&v));','bytes')

def install(lower,harvest=False,fixtures=False):
    lower=Path(lower)
    if (lower/'src').is_dir():lower=lower/'src'
    mod=(here/'projection.rs').read_text()+(here.parent/'record.rs' if harvest else here/'forward.rs').read_text()
    if not harvest:
        services=Path(os.environ.get('CG_LEAD',here.parents[2]))/'styles/oracle/adapter'
        helpers=(services/'helpers.rs').read_text()
        helpers=helpers[helpers.index('pub(crate) fn sides_literal'):helpers.index('pub(crate) fn template_words')]+helpers[helpers.index('fn read_parts'):helpers.index('pub(crate) fn literals')]
        helpers=helpers.replace('crate::lower_computed_k::Graph','computed::Graph')
        roots=(services/'fold_link.rs').read_text()
        services_rs='pub(crate) mod sides { use contract_syntax::{Expr,Span,TemplatePart};\nmod computed {\n'+roots+(services/'computed.rs').read_text()+'}\n'+helpers+'}\n'
        mod+='\n'+'\n'.join(line for line in services_rs.splitlines() if 'record(' not in line)
        mod+='\nmod graph {\n'+(here/'fold_graph.rs').read_text()+'\n}\n'
    if fixtures:
        mod+='\n'+(here/'observe.rs').read_text()
        if not harvest:
            recorder=(here.parent/'record.rs').read_text().split('pub(crate) fn selected')[0]
            mod+='\n'+recorder
            mod=mod.replace('v.truncate(n as usize);','v.truncate(n as usize);if op>=78{capture(op,w,n,&v);}')
            mod=mod.replace('    /* scalar observation */ r\n}', '    if op==86{capture(op,w,r,&[])}r}')
    (lower/'group_bridge.rs').write_text('#![allow(dead_code,unused_imports)]\n'+mod)
    with (lower/'lib.rs').open('a') as f:f.write('\nmod group_bridge;\n')
    g=lower/'grouped.rs'
    original_grouped=g.read_text()
    g.write_text(g.read_text().replace("fn symbol<'a>", "pub(crate) fn symbol<'a>"))
    if not harvest:
        t=g.read_text()
        i=t.index('{',t.index('fn accessory('))
        g.write_text(t[:i+1]+"""
        match cl_ffi::cl_grouped_accessory(apple.as_bytes()).unwrap(){
            0=>None,1=>Some("disclosure"),2=>Some("checkmark"),_=>unreachable!()
        }"""+t[t.index('\n}',i):])
    for (module,name),(op,projection,expected,decode,kind) in entries.items():
        path=lower/(module+'.rs')
        text=path.read_text()
        m=re.search(r'\bfn '+name+r'\b[^\{]*\{',text)
        assert m,(module,name)
        end=text.index('\n    }' if name=='class_with_sides' else '\n}',m.end())
        body=text[m.end():end]
        call='use crate::group_bridge::*;let mut w=Wire::default();'+projection+'let op='+op+';'
        if module=='cells' and name=='rows':
            if harvest:
                call='use crate::group_bridge::*;let mut w=Wire::default();let op=if grouped{3}else{2};if tag=="list" && !grouped{w.element(tag,attrs,children)}else{w.element(tag,&[],&[])}'
            else:
                call='use crate::group_bridge::*;let mut w=Wire::default();let op=if grouped{3}else{2};w.element(tag,&[],&[]);if scalar(op,&w)==0{return false}w.0.clear();w.element(tag,attrs,children);'
        if harvest:
            if name=='over':
                call+="""
                let mut visits=Vec::new();
                let mut walk=Node::walk(std::slice::from_ref(node)).enumerate();
                let f=&mut |n:&Node|{
                    let (i,_)=walk.find(|(_,x)|*x==n).unwrap();
                    visits.extend(w.2[i].to_le_bytes());
                    for _ in Node::walk(std::slice::from_ref(n)).skip(1){walk.next().unwrap();}
                    f(n)
                };"""
            if name=='free_reads' :call+='let start=out.len();'
            ret=m.group()[:-1].rsplit(") -> ",1)
            ret=" -> "+ret[1] if len(ret)==2 and not any(t in ret[1] for t in ["&str","impl "]) else ""
            call+='let answer=(||'+ret+'{'+body+'})();'
            if kind=='scalar':call+='capture(op,&w,'+expected+',&[]);'
            else:call+='let output:Vec<u8>='+expected+';capture(op,&w,output.len().try_into().unwrap(),&output);'
            if name=='over':call=call.replace('let output:Vec<u8>=visits;', 'if answer.is_err(){return answer}let output:Vec<u8>=visits;')
            call+='answer'
        else:call+='let v='+kind+'(op,&w);'+decode
        path.write_text(text[:m.end()]+'\n'+call+text[end:])
    if not harvest:
        shutil.copyfile(here/'rows.rs',lower/'grouped/row_edits.rs')
        with g.open('a') as f:f.write('\nmod row_edits;\n')
        t=g.read_text()
        i=t.index('{',t.index('fn styled('))
        g.write_text(t[:i+1]+"""
        use crate::group_bridge::*;
        let mut w=Wire::default();
        w.roles(class.cx,std::slice::from_ref(node));w.node(node);
        let v=bytes(78+2*separated as u32+swiped as u32,&w);
        row_edits::apply(node,class,&w,&v)"""+t[t.index('\n}',i):])
        msg=lower/'grouped/messages.rs'
        msg.write_text(msg.read_text().replace('use super::{is, Stray};','use super::Stray;'))
        shutil.copyfile(here/'sections.rs',lower/'grouped/section_edits.rs')
        t=g.read_text()
        i=t.index('{',t.index('fn sections('))
        j=t.index('\n}',t.index('fn section('))
        g.write_text(t[:i+1]+'\n    section_edits::sections(style,children,class,declaration_arms)\n}\nmod section_edits;\nuse cell::{over,stray_label,Stray};\n'+t[j+2:])
        # Omit dead private implementations so an accidental fallback
        # becomes a compile error even if no fixture reaches it.
        for path in [lower/'cells.rs',*(lower/'grouped').glob('*.rs')]:
            if path.stem in {'row_edits','section_edits'}:continue
            body=path.read_text()
            body=re.sub(r'(?ms)^(?:///[^\n]*\n)*fn [A-Za-z_]+.*?^}\n','',body)
            path.write_text(body)
        body=g.read_text()
        start=body.index('{',body.index("fn symbol<'a>"))
        body=body[:start+1]+(here/'symbol.rs').read_text()+body[body.index('\n}',start):]
        body=body[:body.index('fn grown_field(')]+body[body.index('pub(crate) fn row('):]
        body=body[:body.index('#[derive(Clone, Copy)]\nstruct Place')]+body[body.index('#[derive(Clone)]\nenum Count'):]
        body=body[:body.index('impl Count {')]+'mod row_edits;\n'
        g.write_text(body)
    if fixtures:
        original=(here.parent/'cases.rs').read_text()
        cases=original.split('#[test]')[0]
        cases+=original[original.index('fn icon('):original.index('#[test]',original.index('fn icon('))]
        if harvest:
            original=original_grouped
            i=original.index('let mut rows = split(&side_rows(attrs, class, span))')
            j=original.index('\n    }',i)
            reference=original[i:j].replace('self.fns.get(f).map(|(_, body)| *body)','None')
            cases+='fn inspect_class(attrs:&[Attr],class:&[Attr])->Result<Vec<Attr>,LowerError>{let span=at();'+reference+'}\n'
        else:cases+=(here/'inspect.rs').read_text()+(here/'dependence.rs').read_text()
        (lower/'grouped/compare_cases.rs').write_text(cases+(here/'replay_cases.rs').read_text())
        with g.open('a') as f:f.write('\n#[cfg(test)] mod compare_cases;\n')
    if harvest:
        shutil.copyfile(here.parent/'cases.rs',lower/'grouped/group_cases.rs')
        with (lower/'grouped.rs').open('a') as f:f.write('\n#[cfg(test)] mod group_cases;\n')
def link(work,overlay,challenge=False):
    root=overlay/'contract/lower'
    ffi=root/'cl_ffi'
    ffi.mkdir()
    identity=hashlib.sha256((work/'libgroups.a').read_bytes())
    for path in (work/'abi/groups.rs',here/'trace.rs',Path(__file__)):
        identity.update(path.read_bytes())
    if challenge:identity.update((here/'challenge.rs').read_bytes())
    version='0.1.0-k'+identity.hexdigest()
    (ffi/'Cargo.toml').write_text(f'[package]\nname="cl-ffi"\nversion="{version}"\nedition="2024"\n[lib]\npath="groups.rs"\n')
    (ffi/'build.rs').write_text('''fn main(){
        println!("cargo:rustc-link-search=native={}",std::env::var("CG_LIB").unwrap());
        println!("cargo:rustc-link-lib=static=groups");
        println!("cargo:rerun-if-env-changed=CG_LIB");
        println!("cargo:rerun-if-changed={}/libgroups.a",std::env::var("CG_LIB").unwrap());
    }''')
    # Observe successful FFI calls, including retries. A Rust early return
    # before the generated native call cannot manufacture a hit.
    binding=(work/'abi/groups.rs').read_text()
    for name,code in [('cl_groups_query','op'),('cl_grouped_accessory','0')]:
        i=binding.index('let st = unsafe { laser_'+name+'(')
        j=binding.index('    Ok(out_ret)',i)
        hook='    trace_result('+code+');\n'
        if challenge:
            dst='dst' if code=='op' else '&mut []'
            hook+=f'    let out_ret=challenged({code},out_ret,{dst});\n'
        binding=binding[:j]+hook+binding[j:]
    if challenge:binding=binding.replace('pub mod ffi {','pub mod ffi {\n'+(here/'challenge.rs').read_text())
    binding=binding.replace('pub mod ffi {','pub mod ffi {\n'+(here/'trace.rs').read_text())
    (ffi/'groups.rs').write_text(binding)
    with (root/'Cargo.toml').open('a') as f:f.write('\n[dependencies.cl-ffi]\npath="cl_ffi"\n')
    lock=overlay/'Cargo.lock'
    assert not lock.is_symlink()
    s=lock.read_text()
    pos=s.index('dependencies = [',s.index('name = "contract-lower"'))+len('dependencies = [')
    lock.write_text(s[:pos]+'\n "cl-ffi",'+s[pos:]+'\n[[package]]\nname = "cl-ffi"\nversion = "'+version+'"\n')
    os.environ['CG_LIB']=str(work)
pred('grouped/inputs','column_row',8,'w.element(tag,attrs,&[]);')
add('grouped/inputs','input_type',9,'w.node(node);','answer.as_ref().map_or(vec![],|s|[b"Y".as_slice(),s.as_bytes()].concat())','(!v.is_empty()).then(||String::from_utf8(v[1..].to_vec()).unwrap())','bytes')
pred('grouped/inputs','switch',10,'w.node(node);')
pred('grouped/inputs','hidden',11,'w.node(node);')
pred('grouped/inputs','text_field',12,'w.node(node);')
for index,name,expr in [(13,'field_kind','w.node(node);'),(14,'field_beside_label','w.nodes(children);')]:
    add('grouped/inputs',name,index,expr,'answer.map_or(0,|x|x as u32+1)','match v {0=>None,1=>Some(Field::Text),2=>Some(Field::Picker),_=>unreachable!()}')
pred('grouped/native','margins_said',15,'w.attrs(attrs);')
add('grouped/native','native_row','16+margins as u32','w.leaf(0,"");','sheet_bytes(&answer)','decode_sheet(&v,span,&[])','bytes')
add('grouped/native','native_rows','18+margins as u32','w.attrs(sheet);let original=sheet.clone();','native_bytes(&original,sheet)','if let Some(a)=original.first(){*sheet=crate::group_bridge::decode_sheet(&v,a.span,&original)}','bytes')
add('grouped/title','title_button',20,'w.roles(cx,children);w.nodes(children);','answer.map_or(u32::MAX,|i|i.try_into().unwrap())','(v!=u32::MAX).then_some(v as usize)')
add('grouped/title','title_face',21,'w.node(node);','extra(node,&answer)','prepend(node,&v)','bytes')
add('grouped/actions','said',22,'w.attrs(attrs);','answer.map_or(0,|x|x as u32+1)','match v {0=>None,1=>Some(false),2=>Some(true),_=>unreachable!()}')
pred('grouped/actions','action_cell',23,'w.roles(cx,children);w.nodes(children);')
add('grouped/actions','disclosure',24,'w.roles(cx,std::slice::from_ref(node));w.node(node);','changes(&w,node,&answer)','patch(&w,node,&v)','bytes')
add('grouped/actions','mark','25+2*button as u32+acting as u32','w.leaf(0,"");','sheet_bytes(answer.as_slice())','decode_sheet(&v,span,&[]).pop()','bytes')
pred('grouped/cell','lines',29,'w.nodes(nodes);')
pred('grouped/cell','text_stack',30,'w.roles(cx,children);w.nodes(children);')
pred('grouped/cell','standard',31,'w.roles(cx,children);w.nodes(children);')
pred('grouped/cell','one_line',32,'w.node(node);')
pred('grouped/cell','stacks',33,'w.node(node);')
add('grouped/cell','stray_label',34,'w.node(node);','''answer.as_ref().map_or(vec![],|s|{
let i=Node::walk(std::slice::from_ref(node)).position(|n|matches!(n,Node::Element{tag,span,..} if *tag==s.tag && *span==s.span)).unwrap();
let k:u32=match s.flow{None=>0,Some("if")=>2,Some("match")=>3,Some("for")=>5,Some("let")=>6,Some("with style")=>7,_=>unreachable!()};
[w.2[i].to_le_bytes(),k.to_le_bytes()].concat()})''','''if v.is_empty(){None}else{
let mut fields=ids(&v);let p=fields.next().unwrap();
let i=w.2.iter().position(|j|*j as usize==p).unwrap();
let Node::Element{tag,span,..}=Node::walk(std::slice::from_ref(node)).nth(i).unwrap() else{unreachable!()};
Some(Stray{tag:tag.clone(),span:*span,flow:match fields.next().unwrap(){0=>None,2=>Some("if"),3=>Some("match"),5=>Some("for"),6=>Some("let"),7=>Some("with style"),_=>unreachable!()}})}''','bytes')
add('grouped/cell','text_lines',35,'w.nodes(nodes);','answer.map_or(vec![],|(a,b)|[u32::try_from(a).unwrap().to_le_bytes(),u32::try_from(b).unwrap().to_le_bytes()].concat())','if v.is_empty(){None}else{let mut fields=ids(&v);Some((fields.next().unwrap(),fields.next().unwrap()))}','bytes')
pred('grouped/value','sized',36,'w.node(node);')
pred('grouped/value','grows',37,'w.node(node);')
add('grouped/value','boxed','38+2*swiped as u32+lines as u32','''let root=w.start(0,"");w.nodes(children);w.nodes(&parts);
let list=w.start(0,"");
for (a,b) in counts {
let p=w.start(0,"");
for n in [a,b] {match n {Count::Known(i)=>w.leaf(27,&i.to_string()),Count::Cond(..)=>w.leaf(28,"")}}
w.end(p);}
w.end(list);w.end(root);let snapshot=parts.clone();''',
'box_bytes(&snapshot,&answer)','apply_box(parts,&v,grow,span)','bytes')
pred('grouped','row_separator',42,'w.attrs(attrs);')
add('grouped','button_context',43,'w.attrs(attrs);','answer.map_or(u32::MAX,|s|attrs.iter().position(|a|a.name==BUTTON_CONTEXT&&matches!(&a.value,Expr::Str(t,_) if t==s)).unwrap().try_into().unwrap())','if v==u32::MAX{None}else{let Expr::Str(t,_)=&attrs[v as usize].value else{unreachable!()};Some(t)}')
pred('grouped','covers_viewport',44,'''let p=w.start(0,"");if let Some(first)=roots.first(){if let Node::Element{tag,attrs,..}=first{w.element(tag,attrs,&[])}else{w.leaf(10,"")}}w.end(p);''')
add('grouped','split',45,'w.attrs(attrs);','split_bytes(attrs,&answer)','apply_split(attrs,&v)','bytes')
add('grouped','unsheet',46,'w.nodes(children);','strip_bytes(children,&answer)','apply_strip(children,&v)','bytes')
add('grouped','style',47,'w.element(tag,attrs,&[]);','style_bytes(&[attrs],answer.as_ref().map(|s|s.unwrap_or("")))','style_result(&[attrs],&v).map(|s|if s.is_empty(){None}else{Some(*STYLES.iter().find(|t|**t==s).unwrap())})','bytes')
add('grouped','grouped_choice',48,'let p=w.start(0,"");for list in [attrs,a,b]{w.attrs(list)}w.end(p);','style_bytes(&[attrs,a,b],answer.as_ref().map(|s|if *s{"Y"}else{""}))','style_result(&[attrs,a,b],&v).map(|s|s=="Y")','bytes')
add('grouped','declaration_arms',49,'''let p=w.start(0,"");for o in ex.owners.iter().chain(ex.requests.values().map(|(o,_)|o)){match o{Owner::Arm{tag,arm}=>w.leaf(29,&format!("{tag:08x}{arm:02x}")),Owner::Root=>w.leaf(30,""),Owner::Instance=>w.leaf(31,"")}}w.end(p);''','arm_bytes(ex,&answer)','v.chunks(10).map(|b|{let t=std::str::from_utf8(b).unwrap();(u32::from_str_radix(&t[..8],16).unwrap(),u8::from_str_radix(&t[8..],16).unwrap())}).collect()','bytes')
add('grouped/lines','stack_lines',50,'w.element("",own,children);','line_bytes(&w,children,&answer,0)','apply_lines(&w,children,&v,0)','bytes')
add('grouped/lines','stack_of_lines',51,'w.node(node);let before=sheet.clone();','parent_lines(&w,node,&answer,Some(&before))','apply_parent(&w,node,&v,Some(sheet),None)','bytes')
add('grouped/lines','subtitle',52,'w.node(node);w.expr_tail(&padding);','parent_lines(&w,node,&answer,None)','apply_parent(&w,node,&v,None,Some(padding))','bytes')
add('grouped/messages','label',54,'let p=w.start(0,tag);for n in children {w.node(n)}w.end(p);','answer.as_bytes().to_vec()','String::from_utf8(v).unwrap()','bytes')
add('grouped/messages','stray_message',55,'let p=w.start(0,&stray.tag);if let Some(s)=stray.flow{w.leaf(0,s)}w.end(p);','answer.as_bytes().to_vec()','String::from_utf8(v).unwrap()','bytes')
pred('grouped/messages','text_label',56,'w.nodes(children);')
pred('grouped/messages','folds',57,'w.label(c,declaration_arms);')
add('grouped/messages','fold_label',58,'w.label(label,declaration_arms);','fold_bytes(&w,label,&answer)','apply_fold(&w,label,&v)','bytes')
shadow='grouped/shadow'
add(shadow,'part',59,'w.attrs(attrs);','answer.map_or(0,|b|b as u32+1)','match v{0=>None,1=>Some(false),2=>Some(true),_=>unreachable!()}')
add(shadow,'mark','60+card as u32','w.leaf(0,"");','sheet_bytes(std::slice::from_ref(&answer))','decode_sheet(&v,span,&[]).pop().unwrap()','bytes')
for op,name in [('62+card as u32','keeps'),(64,'is_shadow'),(65,'moves_to_card')]:
    pred(shadow,name,op,'w.leaf(11,&a.name);')
add(shadow,'class_rows','66+card as u32','w.attrs(rows);let original=rows.clone();','shadow_bytes(&original,rows)','*rows=shadow_rows(&original,&v);','bytes')
add(shadow,'card',68,'let p=w.start(0,"");w.attrs(attrs);w.attrs(authored);w.end(p);','shadow_bytes(attrs,&answer)','shadow_rows(attrs,&v)','bytes')
add(shadow,'transition','69+card as u32','w.expr(&a.value);','transition_edit(&answer.value)','rewrite_shadow(a,&mut v.as_slice())','bytes')
add(shadow,'check_animations',71,'let positions=w.animations(attrs,keyframes);',
'''match &answer{Ok(_)=>vec![],Err(error)=>{
assert_eq!(error.id,"lower-grouped-shadow-animation");let i=attrs.iter().position(|a|a.span==error.span).unwrap();
[positions[i].to_le_bytes().as_slice(),error.message.as_bytes()].concat()}}''',
'''if v.is_empty(){Ok(())}else{let p=ids(&v[..4]).next().unwrap();let i=positions.iter().position(|x|*x as usize==p).unwrap();
crate::err("lower-grouped-shadow-animation",std::str::from_utf8(&v[4..]).unwrap(),attrs[i].span)}''','bytes')
add('grouped/cell','over',72,'w.node(node);','visits','over_nodes(node,&w,&v,f)','bytes')
add('grouped/cell','column',73,'let conds=w.column(node,row,class);','column_answer(node,&answer,&conds)',
'''if v.is_empty(){node.clone()}else{let Node::Element{span,..}=node else{unreachable!()};
super::lines::subtitle(node,column_padding(&conds,&v,*span))}''','bytes')
add('grouped','list_rows','74+cover as u32','let p=w.start(0,style);for a in attrs{w.leaf(11,&a.name)}w.end(p);','sheet_bytes(&answer)','decode_sheet(&v,span,&[])','bytes')
add('grouped','side_rows',76,'let p=w.start(0,"");w.attrs(attrs);w.attrs(class);w.end(p);','sheet_bytes(&answer)','decode_sheet(&v,span,&[])','bytes')
add('grouped','class_with_sides',77,'let p=w.start(0,"");w.attrs(attrs);w.attrs(class);w.end(p);',
'class_plan(attrs,class,span)',
'''apply_class_plan(&v,class,span,&|f|self.fns.get(f).map(|(_,body)|*body))''','bytes')
