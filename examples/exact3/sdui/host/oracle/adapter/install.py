"""Replace selected bodies only in the scratch workspace. Never edit test sources."""
import os, re, shutil
from pathlib import Path
work=Path(os.environ['TMPDIR'])
ref=work/'reference'
host=ref/'sdui/host'
src=host/'src'
original=Path(os.environ['RUST_TREE'])/'sdui/host'
adapter=Path(__file__).parent
shutil.copytree(original/'src',src,dirs_exist_ok=True)
for test in (original/'tests').glob('*.rs'):
    assert test.read_bytes()==(host/'tests'/test.name).read_bytes()
(host/'build.rs').write_text('''
fn main(){
    println!("cargo:rustc-link-search=native={}/abi",std::env::var("TMPDIR").unwrap());
    println!("cargo:rustc-link-lib=static=host");
}
''')
shutil.copyfile(work/'abi/host.rs',src/'k.rs')
with open(src/'lib.rs','a') as f:
    f.write('\nmod k;\n')
def replace(file,name,body):
    path=src/(file+'.rs')
    text=path.read_text()
    match=re.search(r'(?m)^(?P<indent> *)(?:pub(?:\(crate\))? )?fn '+name+r'\b[^\{]+\{',text)
    assert match,name
    stop=text.index('\n'+match['indent']+'}',match.end())
    path.write_text(text[:match.end()]+'\n'+body+'\n'+text[stop:])
replace('scene_project','role_for_kind','Some(crate::k::sh_role(kind as u32).unwrap())')
shutil.copyfile(adapter/'bridge.rs',src/'bridge.rs')
with open(src/'lib.rs','a') as f:
    f.write('mod bridge;\n')
leaf=(original/'src/leaf_scene.rs').read_text()
leaf=leaf[leaf.index('pub const SDV1_MAGIC'):leaf.index('pub fn encode_sdv1')]
leaf=leaf[:leaf.rindex('}')+1]
(src/'leaf_scene.rs').write_text(leaf+'\n'+(adapter/'leaf.rs').read_text())
chart=(original/'src/chart.rs').read_text()
chart=chart[chart.index('pub const FLAG_'):chart.index('impl ChartMark')]+chart[chart.index('/// One pre-projected'):chart.index('impl ChartVectorLowering')]
(src/'chart.rs').write_text(chart+(adapter/'chart.rs').read_text())
project='scene_project'
with open(src/'scene_project.rs','a') as f:
    f.write('\n'+(adapter/'project.rs').read_text())
replace(project,'to_prj1_bytes','encode(self,prev,since_revision)')
replace(project,'from_prj1_bytes','parse(bytes)')
replace(project,'visible_texts','visible(self)')
replace(project,'prj1_max_nodes_for_profile','k::sh_limit(profile.as_bytes()).unwrap() as usize')
replace(project,'hash_series_points','''
    let raw:Vec<_>=points.unwrap_or_default().iter().flat_map(|p|[p.x.to_bits(),p.y.to_bits()]).collect();
    k::sh_series(&raw,points.is_some()).unwrap()
''')
# The API returns &'static str. Resolve a K spelling to a Rust static of the same value.
tags=re.findall(r'NodeKind::\w+ => ("[^"]+"),',(original/'src/scene_project.rs').read_text())
replace(project,'semantic_tag','''
    let mut bytes=[0;32];
    let n=k::sh_tag(kind as u32,&mut bytes).unwrap();
    ['''+','.join(tags)+'''].into_iter().find(|s|s.as_bytes()==&bytes[..n as usize]).unwrap()
''')
# Remove the bypassed private codecs too.
path=src/'scene_project.rs'
s=path.read_text()
path.write_text(s[:s.index('const PRJ1_FLAG_TEXT')]+s[s.index('fn project_action('):])

def transform(file, begin, end, body, start=''):
    path=src/(file+'.rs')
    text=path.read_text()
    a=text.index(begin,text.index(start))
    b=text.index(end,a+len(begin))
    path.write_text(text[:a]+body+'\n'+text[b:])

transform('runtime','impl PoisonLedger for FilePoisonLedger','/// Host container',(adapter/'runtime.rs').read_text())
replace('runtime','bump_revision','*counter=crate::k::sh_revision(*counter).unwrap(); *counter')
replace('runtime','acknowledge_and_bless','self.drive_ack(Some((message_id,widget_hash)))')
replace('runtime','acknowledge_committed_revision','self.drive_ack(None)')
replace('runtime','set_string_cell','self.set_cell(host,cell_idx,ScalarValue::Str(value.to_owned()))')
transform('runtime','        if let ScalarValue::Str(s) = &value','        let prev_graph_state','''
        let size=if let ScalarValue::Str(s)=&value {s.len()}else{0};
        crate::bridge::error(crate::k::sh_edit_guard(size as _,true,false,false,self.graph.is_some()).unwrap())?;
        let graph=self.graph.as_mut().unwrap();''','pub fn set_cell')
transform('runtime','        let action = self','        let prev_graph_state','''
        let a=self.nodes.get(node_idx).map(|x|&x.action);
        let emit=matches!(a,Some(NodeAction::Local{emit:Some(_),..}));
        crate::bridge::error(crate::k::sh_edit_guard(0,a.is_some(),emit,user_gesture,self.graph.is_some()).unwrap())?;
        let action=a.unwrap().clone();
        let graph=self.graph.as_mut().unwrap();''','pub fn press_node')
remote='remote_runtime'
with open(src/'remote_runtime.rs','a') as f:
    f.write('\n'+(adapter/'remote.rs').read_text())
replace(remote,'begin_push_connection','self.stream_op(1,stream_id,epoch).map(|_|())')
replace(remote,'cancel_stream','self.stream_op(2,stream_id,0).unwrap();')
replace(remote,'reset_push_stream','self.stream_op(3,0,0).unwrap();')
replace(remote,'next_local_revision','crate::k::sh_revision(self.revision).unwrap()')
replace(remote,'invoke_server_action','self.dispatch(node_idx)')
replace(remote,'validate_patchable_slot','crate::bridge::error(crate::k::sh_patchable(nodes.get(slot_idx as usize).map_or(255,|n|n.kind as u32)).unwrap())')
transform(remote,'        if snap.envelope_digest','        let mut budget','''
        crate::bridge::error(crate::k::sh_restore(self.local_envelope_digest,snap.envelope_digest,
            self.canonical_url.is_some(),snap.canonical_url.is_some(),self.canonical_url.as_deref().unwrap_or("").as_bytes(),
            snap.canonical_url.as_deref().unwrap_or("").as_bytes()).unwrap())?;''')
for func,end,op,result in [
    ('feed_stream_bytes_with_rev','let mut dec =',5,'self.visible_texts()'),
    ('feed_push_chunk_detailed','let decoded =',4,'()'),
    ('apply_decoded_frame','match frame {',5,'(self.visible_texts(),false)')]:
    transform(remote,'        if self.rejected_stream_gen == Some(stream_id)', '        '+end,
              '        if !self.stream_op('+str(op)+',stream_id,0)? {return Ok('+result+');}', 'fn '+func+'(')
transform(remote,'        if !self.has_skeleton','        for (slot_idx, _)','''
        let rc=crate::k::sh_delta_gate(self.has_skeleton,self.skeleton_id,skeleton_id,seq,self.last_seq,patches.len() as _).unwrap();
        if rc==17 {return Ok((self.visible_texts(),false));}
        crate::bridge::error(rc)?;''','fn apply_live_slot_delta')
replace('ffi','wire_err_code','crate::k::sh_wire_error(err as u32+1).unwrap()')
transform('ffi','        let height = if viewport_height_px','        Box::into_raw','        let height=crate::k::sh_viewport(viewport_height_px).unwrap();')
path=src/'ffi.rs'
s=path.read_text()
# Only the platform performs raw pointer conversion and copying.
s=s.replace('if bytes.len() > out_cap || out_ptr.is_null() {','if crate::k::sh_copy(bytes.len() as _,out_cap as _,out_ptr.is_null(),true).unwrap()!=0 {')
def capacity(m):
    x,cap=m.groups()
    ptr='out_name_ptr' if cap=='out_name_cap' else 'out_ptr'
    return f'''let status=crate::k::sh_copy({x}.len() as _,{cap} as _,{ptr}.is_null(),false).unwrap();
        if status!=0 {{return status;}}'''
s,n=re.subn(r'if ([\w.]+).len\(\) > (out_(?:name_)?cap) \{\s*return SDUI_ERR_BUFFER_TOO_SMALL;\s*\}',capacity,s)
assert n==7,n
s=re.sub(r'if (out_(?:name_)?ptr).is_null\(\) \{\s*return SDUI_ERR_INVALID_ARG;\s*\}','',s)
path.write_text(s)
replace(project,'to_json_bytes','json(self)')
transform('ffi','        self.last_texts_json =','        let prev =','''
        let mut data=vec![];
        let spans:Vec<_>=texts.iter().map(|s|crate::bridge::put(&mut data,s.as_bytes())).collect();
        let mut buf=vec![0;2+3*spans.len()+6*data.len()];
        let n=crate::k::sh_texts(&spans,&data,&mut buf).unwrap();
        self.last_texts_json=crate::bridge::finish(buf,n).unwrap();
''')
transform('ffi','        if self.widgets.contains_key','        if self.remotes.contains_key','''
        let profile=self.host.arenas.profile(SubArenaId(arena_id)).map_or(0,|p|p as u32+1);
        let rc=crate::k::sh_profile(self.widgets.contains_key(&arena_id),profile,1).unwrap();
        if rc!=0{return Err(rc);}
''','fn ensure_remote(')
transform('ffi','        if h.remotes.contains_key','        if let Some(existing)','''
        let profile=h.host.arenas.profile(SubArenaId(arena_id)).map_or(0,|p|p as u32+1);
        let rc=crate::k::sh_profile(h.remotes.contains_key(&arena_id),profile,2).unwrap();
        if rc!=0{return rc;}
''','fn exact_sdui_mount_x3wd_widget(')
transform(project,'fn project_action(','pub fn commit_projected_scene(', (adapter/'nodes.rs').read_text())
replace(project,'commit_projected_scene',(adapter/'commit.rs').read_text())
replace('runtime','lower_charts','''
    let graph=self.graph.as_ref().ok_or(WireError::InvalidTag)?;
    crate::scene_project::charts(&self.nodes,graph,&self.style_presets)?.into_iter().filter_map(|n|n.chart)
        .map(|c|lower_chart(ChartMark::from_u8(c.mark).ok_or(WireError::InvalidTag)?,c.series_idx,
              graph.series_name(c.series_idx).unwrap_or("series"),
              graph.series_points(c.series_idx).ok_or(WireError::InvalidTag)?,c.fmt,viewport_w,viewport_h)
              .map_err(|_|WireError::BudgetExceeded)).collect()
''')
