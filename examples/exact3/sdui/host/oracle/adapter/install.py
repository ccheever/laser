"""Replace selected bodies only in the scratch workspace. Never edit test sources."""
import os, re, shutil
from pathlib import Path
work=Path(os.environ['TMPDIR'])
ref=work/'reference'
host=ref/'sdui/host'
src=host/'src'
for example in ['sh_record','sh_compare','sh_bench']:
    (host/'examples'/(example+'.rs')).unlink(missing_ok=True)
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
    match=re.search(r'(?m)^(?P<indent> *)(?:pub(?:\(crate\))? )?(?:unsafe )?fn '+name+r'\b[^\{]+\{',text)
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
tags=['"'+t+'"' for t in re.search(r'SH_TAGS: Slice\[u8\]=b"([^"]+)"',Path('scene_project.lsrk').read_text())[1].strip('|').split('|')]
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
remote='remote_runtime'
transform(remote,'    closed_stream_gen: u64,','    pending_cold_sync:', '    push: crate::k::ShPush,')
transform(remote,'            closed_stream_gen: 0,','            pending_cold_sync:', '            push: crate::k::ShPush::default(),')
transform(remote,'    slot_values: BTreeMap<u16, ScalarValue>,','    last_seq:', '    slot_values: crate::bridge::Slots,','struct StagedColdSync')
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
replace(remote,'feed_stream_bytes_with_rev','''
    if !self.stream_op(5,stream_id,0)? {return Ok(self.visible_texts());}
    let mut dec=StreamDecoder::new(Profile::FirstParty);
    let frames=dec.push(stream_bytes)?;
    dec.finish()?;
    self.replay_frames(1,session,arenas,stream_id,frames,&mut 0,&mut next_rev)?;
    Ok(self.visible_texts())
''')
replace(remote,'feed_push_chunk_detailed','''
    *out_applied=0; *out_keepalives=0;
    if !self.stream_op(4,stream_id,0)? {return Ok(());}
    let d=self.push_decoder.push(chunk)?;
    *out_keepalives=d.keepalives;
    self.replay_frames(2,session,arenas,stream_id,d.frames,out_applied,&mut next_rev)
''')
replace(remote,'deliver_frame_with_rev','''
    let frame=decode_x3rs(frame_bytes,&mut DecodeBudget::first_party_remote().track())?;
    if self.stream_op(5,stream_id,0)? {
        self.replay_frames(0,session,arenas,stream_id,vec![(frame,frame_bytes.to_vec())],&mut 0,&mut next_rev)?;
    }
    Ok(self.visible_texts())
''')
transform(remote,'    fn apply_live_slot_delta(', '    pub fn invoke_server_action(', '')
transform(remote,'        if skeleton_id != snap.skeleton_id','        Ok(texts)','''
        let mut w=self.cursor_words();
        bridge::error(k::sh_snapshot(skeleton_id,snap.skeleton_id,&mut w).unwrap())?;
        for &slot_idx in snap.slot_values.keys(){validate_patchable_slot(&nodes,slot_idx)?;}
        w[2]=version as _; w[3]=snap.last_seq;
        let c=StagedColdSync{stream_id:0,skeleton_id,skeleton_version:version,nodes,
            skeleton_bytes:snap.skeleton_bytes.clone(),style_presets:decode_optional_spt1(&style_ir)?,
            slot_values:bridge::Slots::from_map(&snap.slot_values)?,last_seq:snap.last_seq};
        self.publish(session,arenas,self.next_local_revision(),c,&w)?;
        let texts=self.projected.visible_texts();''')
replace(remote,'node_display_text','child(idx,node,slot_values)')
replace(remote,'reconcile_islands_pure',(adapter/'islands.rs').read_text())
replace(remote,'set_island_local_state','''
    let row=self.island_index(component_id,slot_name).ok_or(WireError::InvalidTag)?;
    self.islands.values_mut().nth(row).unwrap().local_state.insert(key.into(),value);
    Ok(())
''')
replace(remote,'resume_cursor','''
    let c=self.committed();
    (c[0]!=0,c[1],c[2],c[3])
''')
replace(remote,'save_keep_snapshot','''
    let c=self.committed();
    KeepSnapshot{envelope_digest:c[4],canonical_url:self.canonical_url.clone(),skeleton_id:c[2],
        skeleton_bytes:self.skeleton_bytes.clone(),last_seq:c[3],slot_values:self.slot_values.clone()}
''')
transform(remote,'                local_rev = local_rev.wrapping_add(1);','                local_rev\n','                local_rev=k::sh_revision(local_rev).unwrap();')
replace('ffi','wire_err_code','crate::k::sh_wire_error(err as u32+1).unwrap()')
transform('ffi','        let height = if viewport_height_px','        Box::into_raw','        let height=crate::k::sh_viewport(viewport_height_px).unwrap();')
path=src/'ffi.rs'
s=path.read_text()
# Only the platform performs raw pointer conversion and copying.
s=s.replace('if bytes.len() > out_cap || out_ptr.is_null() {','if crate::k::sh_copy(u64::try_from(bytes.len()).unwrap(),u64::try_from(out_cap).unwrap(),out_ptr.is_null(),true).unwrap()!=0 {')
def capacity(m):
    x,cap=m.groups()
    ptr='out_name_ptr' if cap=='out_name_cap' else 'out_ptr'
    return f'''let status=crate::k::sh_copy(u64::try_from({x}.len()).unwrap(),u64::try_from({cap}).unwrap(),{ptr}.is_null(),false).unwrap();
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
replace('runtime','lower_charts',(adapter/'charts.rs').read_text())
with open(src/'runtime.rs','a') as f:
    f.write('\n'+(adapter/'widget.rs').read_text())
replace('runtime','mount_skeleton_frame','self.install(host,self.message_id,self.widget_hash,frame_bytes,quota,None).map(Result::unwrap)')
replace('runtime','remount_preserving','self.install(host,message_id,widget_hash,frame_bytes,quota,Some(fallback))')
replace('runtime','evict_saving_snapshot','self.release(host,true)')
transform('runtime','        let _ =','        Ok(WidgetStepOutcome','        self.release(host,false);','fn enter_fallback(')
replace('runtime','press_node','self.edit(host,None,node_idx,user_gesture)')
replace('runtime','set_cell','self.edit(host,Some((cell_idx,value)),0,false)')
transform('ffi','        Ok(self\n            .remotes','    }','''
        self.remotes.insert(arena_id,RemoteRegion::new(SubArenaId(arena_id),digest,comps,actions));
        Ok(self.remotes.get_mut(&arena_id).unwrap())''','fn ensure_remote(')
transform('ffi','        let sub_id = SubArenaId(arena_id);','    })','        h.unmount(arena_id)','fn exact_sdui_unmount_arena(')
transform('ffi','        let detent = if large_detent','        SDUI_OK','        h.artifact_ctl.set(Some(id),large_detent);')
s=path.read_text().replace('ArtifactSessionController::new(viewport_height_px, [])','Sheet::new(viewport_height_px)')
s=s.replace('artifact_ctl: ArtifactSessionController','artifact_ctl: Sheet')
s=s.replace('h.artifact_ctl.dismiss_sheet();','h.artifact_ctl.set(None,false);')
# The session allowed_actions set is shared by registrations and outbound dispatch.
s=s.replace('h.artifact_ctl.allowed_actions.insert(name.to_owned());','')
s=s.replace('BTreeMap<u32, ','Handles<').replace('BTreeMap::new()','Handles::new()')
s=s.replace('applied > 0 && remote.revision != prev_rev','k::sh_changed(prev_rev,remote.revision,u64::try_from(applied).unwrap()).unwrap()')
s=re.sub(r'([.\w]+) != prev_rev',r'k::sh_changed(prev_rev,\1,1).unwrap()',s)
s=re.sub(r'u32::try_from\((applied|keepalives)\).unwrap_or\(u32::MAX\)',r'k::sh_tally(u64::try_from(\1).unwrap()).unwrap()',s)
path.write_text(s+'\n'+(adapter/'ffi.rs').read_text())
transform('runtime','    pub fn new(session_id:', '    /// Construct a `WidgetHost` backed', '''
    pub fn new(session_id:u64)->Self {Self::start(session_id,None)}
''')
replace('runtime','with_poison_ledger','Self::start(session_id,Some(ledger))')
binding=src/'k.rs'
def observe(m):
    return m[0]+'\n    if crate::k::after("'+m[1]+'"){return Err(LaserError::Fail(8712));}\n    crate::k::observed("'+m[1]+'");'
text,count=re.subn(r'(?ms)^pub fn (sh_\w+)\(.*?LaserError::from_status\(st\)\?;',observe,binding.read_text())
def skip(m):
    return m[0]+'\n    if crate::k::skip("'+m[1]+'"){return Err(LaserError::Fail(8711));}'
text,guards=re.subn(r'(?m)^pub fn (sh_\w+)\([^\n]+\{',skip,text)
assert count==guards>0,(count,guards)
binding.write_text(text+'\n'+(adapter/'trace.rs').read_text())

runtime=src/'runtime.rs'
s=runtime.read_text().replace("state: WidgetRenderState::Streaming,", "state: render(0,0,0,0),")
s=s.replace("reason: &str,", "state: WidgetRenderState,")
a=s.index("        self.state = WidgetRenderState::FallbackQuarantined")
b=s.index("        self.release(host,false);",a)
reason=re.search(r'SH_QUARANTINE: Slice\[u8\]=b("[^"]+")',Path("runtime.lsrk").read_text())[1]
runtime.write_text(s[:a]+"        self.state=state;\n"+s[b:]+"\nconst QUARANTINE:&str="+reason+";\n")
s=path.read_text().replace("BTreeSet<String>", "Registry").replace("BTreeSet::new()", "Registry::default()")
for prop,flag in [('registered_components','false'),('allowed_actions','true')]:
    start=s.index(f'        h.{prop}.insert(')
    end=s.index('        SDUI_OK',start)
    s=s[:start]+f'        if let Err(e)=h.register({flag},name){{return wire_err_code(e);}}\n'+s[end:]
    s=s.replace(f'self.{prop}.clone()',f'self.{prop}.names()')
path.write_text(s)
transform('ffi','        if let Some(existing) = h.widgets','    })','        h.mount(arena_id,message_id,widget_hash,frame,fallback)','fn exact_sdui_mount_x3wd_widget(')
# No typed scene or generation pair lives in the FFI layer.
s=path.read_text()
s=s.replace('Handles<(ProjectedScene, Option<ProjectedScene>)>', 'Handles<SceneLoan>')
s=s.replace('.map(|(cur, _)| cur.to_json_bytes())', '.map(|loan|loan.export(false,0).unwrap())')
s=s.replace('.unwrap_or_else(|| b"{}".to_vec())', '.unwrap_or_else(||SceneLoan::empty().export(false,0).unwrap())')
s=s.replace('let Some((cur, _)) = h.projected_scenes','let Some(loan) = h.projected_scenes')
s=s.replace('let bytes = cur.to_json_bytes();','let bytes=loan.export(false,0).unwrap();')
s=s.replace('let Some((cur, prev)) = h.projected_scenes','let Some(loan) = h.projected_scenes')
s=s.replace('match cur.to_prj1_bytes(prev.as_ref(), since_revision)', 'match loan.export(true,since_revision)')
path.write_text(s+'\nuse crate::scene_project::pack;\n'+(adapter/'history.rs').read_text())
transform('ffi','        let prev = self.projected_scenes','    }\n\n    fn ensure_remote','''
        let mut loan=self.projected_scenes.remove(&arena_id).unwrap_or_else(SceneLoan::empty);
        loan.publish(scene).unwrap();
        self.projected_scenes.insert(arena_id,loan);
        self.last_arena_id=Some(arena_id);''')
transform('ffi','        let node = h','        let bytes = match crate::leaf_scene','''
        let widget=h.widgets.get(&arena_id);
        let remote=h.remotes.get(&arena_id);
        let node=match k::sh_select(node_idx as _,widget.map_or(0,|v|u64::try_from(v.nodes.len()).unwrap()),remote.map_or(0,|v|u64::try_from(v.nodes.len()).unwrap())).unwrap(){
            1=>&widget.unwrap().nodes[node_idx as usize],
            2=>&remote.unwrap().nodes[node_idx as usize],
            _=>return SDUI_ERR_INVALID_ARG
        };''','fn exact_sdui_copy_arena_leaf_scene(')
transform('ffi','        let Some(inst) = remote.islands','            Some(ScalarValue::Number(v))','''
        let Some(row)=remote.island_index(comp,slot) else{return SDUI_ERR_INVALID_DATA};
        let inst=remote.islands.values().nth(row).unwrap();
        let mut data=vec![];
        let keys:Vec<_>=inst.local_state.keys().flat_map(|s|[crate::bridge::put(&mut data,s.as_bytes()),0]).collect();
        let pos=k::sh_find(&data,&keys,key.as_bytes(),b"").unwrap();
        match pos.checked_sub(1).and_then(|i|inst.local_state.values().nth(i as usize)) {''')

# The JNI helpers also compile in the host unit tests. Leave the macro
# expansion and its tests untouched.
jni=src/'jni.rs'
s,tests=jni.read_text().split('#[cfg(test)]\nmod tests {')
s=s.replace('u32::try_from(arena_id)','jni_index(arena_id,false)').replace('u32::try_from(node_idx)','jni_index(node_idx,false)').replace('u32::try_from(chart_idx)','jni_index(chart_idx,false)')
s=s.replace('u16::try_from(cell_idx)','jni_index(cell_idx,true).map(|v|v as u16)')
jni.write_text(s+(adapter/'jni.rs').read_text()+'''
fn jni_index(v:i32,cell:bool)->std::result::Result<u32,std::num::TryFromIntError>{
    u32::try_from(crate::k::sh_jni_index(v,cell).unwrap())
}
#[cfg(test)]
mod tests {'''+tests)
replace('jni','handle_from_jlong','''
    crate::k::sh_jni_handle(raw as u64,std::mem::align_of::<ExactSduiHost>() as u64)
        .unwrap().then_some(raw as usize as *mut ExactSduiHost)
''')
replace('jni','copy_sized','''
    let mut len=0;
    let probe=call(ptr::null_mut(),0,&mut len);
    match crate::k::sh_jni_copy(true,probe,len as u64).unwrap(){
        1=>(),
        2=>return Some(Vec::new()),
        _=>return None
    }
    let mut bytes=vec![0;len];
    let mut written=0;
    let rc=call(bytes.as_mut_ptr(),len,&mut written);
    if crate::k::sh_jni_copy(false,rc,written as u64).unwrap()!=2{return None}
    bytes.truncate(written);
    Some(bytes)
''')
replace('jni','take_widget_event_framed','    unsafe{framed(raw,arena_id,None)}')
replace('jni','invoke_server_action_framed','    unsafe{framed(raw,arena_id,Some(node_idx))}')
assert jni.read_text().endswith(tests)

# A pending event lives in the mounted widget's loan. Unmount drops
# the loan and a successful replacement clears it on K's instruction.
s=path.read_text().replace('widgets: Handles<WidgetRegion>', 'widgets: Handles<Mounted>')
s=s.replace('    pending_widget_events: Handles<Vec<u8>>,\n','')
s=s.replace('            pending_widget_events: Handles::new(),\n','')
s=s.replace('self.pending_widget_events.remove(&id);','')
s=s.replace('self.pending_widget_events.remove(&arena);','if let Some(v)=self.widgets.get_mut(&arena){v.clear();}')
s=s.replace('self.widgets.insert(arena,pending.take().unwrap())',
            'self.widgets.insert(arena,Mounted{region:pending.take().unwrap(),sizes:[0;2],event:vec![]})')
path.write_text(s)
transform('ffi','                    match encode_length_prefixed_event','                }\n                SDUI_OK','''
                    return h.widgets.get_mut(&arena_id).unwrap().queue(&action,&payload);''')
transform('ffi','        let Some(bytes) = h.pending_widget_events','        SDUI_OK\n    })','''
        *len_ref=0;
        let Some(v)=h.widgets.get_mut(&arena_id) else{return SDUI_OK};
        let status=k::sh_pending(2,b"",b"",out_cap as u64,out_ptr.is_null(),&mut v.sizes,&mut v.event).unwrap();
        *len_ref=v.sizes[1] as usize;
        if status!=0{return status}
        if *len_ref!=0{
            unsafe{std::ptr::copy_nonoverlapping(v.event.as_ptr(),out_ptr,*len_ref)};
        }''')
assert 'pending_widget_events' not in path.read_text()
