"""Reproduce the crate's private clock and palette probes in scratch."""
from pathlib import Path
import shutil
base=Path('animation/oracle').resolve()
vectors={'listing':(1,16),'clock':(434,92),'palette':(13,0),'stage':(1,1200),'arm':(8,0),'mix':(5,0),'crowd':(3,0),'rig':(5,0),'placed':(12,0),'expanded':(1,0),'active':(192,152)}

def harvest(run,work,src,flags,update):
    draw=(src/'animate_draw.rs').read_text()
    model=(src/'model_draw.rs').read_text()
    (work/'draw_body.rs').write_text(
        model[model.index('fn material_text('):model.index('pub(super) fn report(')]+
        draw[draw.index('pub(super) fn text('):draw.index('pub(super) fn frame(')]+
        'fn report(model:AnimatedModel,part:usize,rows:&[Matrix],view:&ViewMath,world:Matrix)->Option<Option<Placed>>{\n'+
        draw[draw.index('    let part_record ='):])
    for f in ['text.rs','lit.wgsl','model.wgsl','model_sampling.wgsl','animate.wgsl']:
        shutil.copy(src/f,work)
    shutil.copy(base/'draw.rs',work)
    raw=(src/'animate.rs').read_text()
    (work/'active_body.rs').write_text('impl Table {\n'+raw[raw.index('    fn active('):raw.index('    fn find(')]+'}\n')
    shutil.copy(base/'slots.rs',work)
    (work/'rig_body.rs').write_text(
        'impl Host { fn bind(&mut self,model:exact_game_asset::animation::AnimatedModel)->Result<(),Refused>{let i=0;\n'+
        raw[raw.index('        for p in 0..model.geometry.counts()[2] {'):raw.index('        self.staged.resize(')]+
        'Ok(())}\n'+raw[raw.index('    fn material('):raw.index('    fn register(')]+'}\n')
    shutil.copy(base/'rig.rs',work)
    tests=src.parent/'tests'
    for f in ['crowd.hex','arm.hex']: shutil.copy(tests/f,work)
    scene=(tests/'animation_scene/mod.rs').read_text()
    ref=(tests/'animation_scene/reference.rs').read_text()
    blend=(tests/'animation_blends.rs').read_text()
    (work/'fixtures.rs').write_text(
        'mod animation_scene {\n'+scene[scene.index('pub fn record()'):scene.index('pub fn setup(')].replace('../arm.hex','arm.hex')+
        '}\nmod reference {\n'+ref[:ref.index('pub fn frozen(')]+'}\n'+
        blend[blend.index('fn record()'):blend.index('fn picture(')])
    shutil.copy(base/'pose.rs',work)
    upload=(src/'animate_upload.rs').read_text()
    (work/'stage_body.rs').write_text(upload[upload.index('fn stage('):upload.index('pub(super) fn frame(')])
    shutil.copy(base/'stage.rs',work)
    shutil.copy(src/'palette_bytes.rs',work/'bytes.rs')
    raw=(src/'animate_clock.rs').read_text()
    # Expose only the private rows and the two test entry points to the observer.
    raw=raw.replace('#[cfg(test)]\nmod tests {','pub mod tests {')
    raw=raw.replace('    #[test]\n    fn ','    pub fn ')
    raw=raw.replace('    previous: Option<FrameClips>,','    pub previous: Option<FrameClips>,')
    raw=raw.replace('    tick: Tick,','    pub tick: Tick,')
    line='fn check(pair: &ClockPair, previous: FrameClips, current: FrameClips) {'
    assert raw.count(line)==1
    raw=raw.replace(line,line+'\n        crate::observe(pair,previous,current);')
    (work/'clocks.rs').write_text(raw)
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    for name,(n,size) in vectors.items():
        data=(work/(name+'.bin')).read_bytes()
        if size: assert len(data)==n*size,(name,len(data))
        p=base/(name+'.hex')
        if update:p.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(p.read_text()),'animation drift in '+name

def cases(info,literal):
    info['vectors']={}
    code=''
    for name,(n,size) in vectors.items():
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if size: assert len(data)==n*size
        code+=literal('G3_ANIM_'+name.upper(),data)
        info['vectors'][name]=n
    # Only the test unit gets this second entry. The real stage is also
    # exercised as-is. Dirty output before each repeat so skipping the
    # second composition cannot silently reuse the warm-up matrices.
    body=(base.parent/'workload.lsrk').read_text().split('pub fn g3_palette_work(',1)[1]
    marker='else if stage==1:\n'
    assert body.count(marker)==1
    probe=body.replace(marker,marker+'\t\t\tworlds[0]=42.0\n\t\t\tpalette[0]=42.0\n')
    return code+'\n'+(base/'replay.lsrk').read_text()+'\n@export_abi\npub fn g3_probe_recompose('+probe

mutations=[]
mutations += [
 ('previous: current, has_previous: 0','previous: 0, has_previous: 0'),
 ('if restart or tick<pair.tick','if restart and tick<pair.tick'),
 ('if tick!=pair.tick: return G3ClockPair','if tick==pair.tick: return G3ClockPair'),
 ('if pair.has_previous==0: return g3_clock_pair_new','if pair.has_previous!=0: return g3_clock_pair_new'),
 ('previous: pair.previous, has_previous: 1','previous: current, has_previous: 1'),
 ('if tick<=pair.tick: return pair','if tick<pair.tick: return pair'),
 ('current: pair.current, previous: pair.current','current: pair.current, previous: pair.previous'),
 ('pair.has_previous!=0 and (previous_moving','pair.has_previous!=0 or (previous_moving'),
 ('previous_moving or pair.previous!=pair.current','previous_moving and pair.previous!=pair.current'),
 ('if current_moving or moving','if current_moving and moving'),
 ('if tick>pair.tick: bits=bits|4','if tick>=pair.tick: bits=bits|4'),
 ('if (flags&2)!=0: return phase','if (flags&1)!=0: return phase'),
 ('pair.has_previous!=0 and f32_from_bits(phase)','pair.has_previous!=0 or f32_from_bits(phase)'),
 ('f32_from_bits(phase)<1.0','f32_from_bits(phase)<=1.0'),
 ('completed: as_u64(pair.previous), remaining: as_u64(phase)','completed: as_u64(pair.current), remaining: as_u64(phase)'),
 ('completed: as_u64(pair.current), remaining: 0','completed: as_u64(pair.current), remaining: as_u64(phase)'),
 ('var n=words.len/12','var n=words.len/13'),
 ('if n>dst.len/48: n=dst.len/48','if n>dst.len/48: n=dst.len/49'),
 ('for j in 0..<4: dst[i*4+j]','for j in 0..<3: dst[i*4+j]'),
 ('as_u8(x>>(j*8))','as_u8(x>>(j*7))'),
 ('return n*48','return n*47'),
]
mutations += [
 ('if registered: return g3_anim_refuse(1)','if not registered: return g3_anim_refuse(1)'),
 ('instances==0 or rows==0','instances==0 and rows==0'),
 ('slots>134217728/48/as_u64(rows)','slots>=134217728/48/as_u64(rows)'),
 ('as_u64(vertices)*20+4','as_u64(vertices)*20+3'),
 ('if weights>134217728','if weights>134217748'),
 ('if marked or not visible','if marked and not visible'),
 ('if n==dirty.len: return g3_anim_refuse(2)','if n==dirty.len: return g3_anim_refuse(1)'),
 ('if dirty[mid]<i: left','if dirty[mid]>i: left'),
 ('if left<n and dirty[left]==i','if left<n and dirty[left]!=i'),
 ('dirty[n-j]=dirty[n-j-1]','dirty[n-j]=dirty[n-j]'),
 ('dirty[left]=i','dirty[left]=n'),
 ('if fresh or weights!=revision','if fresh and weights!=revision'),
 ('if at!=revision: action=action|2','if at==revision: action=action|2'),
 ('return live and (not scoped or scope==view)','return live and (scoped or scope==view)'),
 ('return fresh or not known or old_revision!=revision','return fresh or known or old_revision!=revision'),
 ('old_revision!=revision or old_phase!=phase','old_revision==revision or old_phase!=phase'),
 ('or old_phase!=phase','or old_phase==phase'),
 ('nodes>words.len/12: return g3_anim_refuse(1)','nodes>=words.len/12: return g3_anim_refuse(1)'),
 ('if count>as_u64(stride)','if count>=as_u64(stride)'),
 ('or count>as_u64(dst.len/48)-row','or count>=as_u64(dst.len/48)-row'),
 ('if selected[i]>=nodes','if selected[i]>nodes'),
 ('let at=selected[i]*12','let at=i*12'),
 ('let start=as_u32(row)*48','let start=as_u32(row)*47'),
 ('words: words.tail(nodes*12)','words: words.tail(nodes*12+1)'),
 ('if start==end: return g3_anim_refuse(0)','if start!=end: return g3_anim_refuse(0)'),
 ('if has_last and last_end==start','if has_last and last_end!=start'),
 ('detail: 2, completed: last_start','detail: 2, completed: start'),
 ('if weights: return G3Upload','if not weights: return G3Upload'),
 ('offset: start, bytes: end-start','offset: start, bytes: end'),
]
mutations += [
 ('if spans.len<15: return 827','if spans.len<15: return 824'),
 ('if result!=0: return result','if result!=0: return 824'),
 ('if b[5]==1: return 1','if b[5]==1: return 0'),
 ('b.read_u32_le(16)>stride','b.read_u32_le(16)>=stride'),
 ('spans.len<15 or b.len<40','spans.len<=15 or b.len<40'),
 ('or spans[14]!=b.len','or spans[14]==b.len'),
 ('if spans[i]>spans[i+1]: return false','if spans[i]<spans[i+1]: return false'),
 ('spans[7]-spans[6]!=count*56','spans[7]-spans[6]==count*56'),
 ('spans[9]-spans[8]!=clips*24','spans[9]-spans[8]!=clips*23'),
 ('as_u64(count)*24*as_u64(clips)','as_u64(count)*23*as_u64(clips)'),
 ('poses[i]=f32_from_bits(words[i])','poses[i]=f32_from_bits(0)'),
 ('if words.len!=10*nodes','if words.len==10*nodes'),
 ('poses.len!=10*nodes','poses.len==10*nodes'),
 ('worlds.len!=12*nodes','worlds.len==12*nodes'),
 ('palette.len!=12*joints','palette.len==12*joints'),
 ('n>3 or clocks.len!=n*3','n>=3 or clocks.len!=n*3'),
 ('or clocks.len!=n*3','or clocks.len==n*3'),
 ('entries[0]=clocks[1]','entries[0]=0'),
 ('entries[1]=as_u64(b.read_u32_le(spans[8]+24*index0+16))','entries[1]=0'),
 ('entries[2]=clocks[2]','entries[2]=0'),
 ('start[0]=index0*width','start[0]=0'),
 ('start[1]=index1*width','start[1]=0'),
 ('start[2]=index2*width','start[2]=0'),
 ('entries[3]=clocks[4]','entries[3]=0'),
 ('entries[5]=clocks[5]','entries[5]=0'),
 ('entries[6]=clocks[7]','entries[6]=0'),
 ('entries[8]=clocks[8]','entries[8]=0'),
 ('if status!=0: return 824','if status==0: return 824'),
]
mutations += [
 ('if not enabled: return 0','if enabled: return 0'),
 ('if arrived: return 1','if not arrived: return 1'),
 ('if n==0: return 1\n\tif request','if n==0: return 0\n\tif request'),
 ('request.len%2!=0','request.len%2==0'),
 ('index.len<request.len/2','index.len<=request.len/2'),
 ('if b.read_u64_le(p+8)!=request[i*2]','if b.read_u64_le(p+8)==request[i*2]'),
 ('if as_u64(b.read_u32_le(p+16))!=request[i*2+1]','if as_u64(b.read_u32_le(p+16))==request[i*2+1]'),
 ('else: index[i]=j','else: index[i]=i'),
 ('if not found and error==0','if not found or error==0'),
 ('return ready and active','return ready or active'),
 ('active and (before==0 or now==0)','active and (before==0 and now==0)'),
 ('if prior!=0: chosen=1','if prior==0: chosen=1'),
 ('if chosen==1: key=0x3f800000','if chosen==1: key=0'),
 ('if chosen==1 and current!=0','if chosen==1 or current!=0'),
 ('if not ready or (sampled','if not ready and (sampled'),
 ('sampled and old_revision==revision','sampled and old_revision!=revision'),
 ('and old_phase==key','and old_phase!=key'),
 ('if nodes.len<n or spans[6]<40','if nodes.len<=n or spans[6]<40'),
 ('if src>count or size>count-src','if src>count or size>=count-src'),
 ('or size>room-base-dst','or size>=room-base-dst'),
 ('nodes[b.read_u32_le(binding)]=1','nodes[b.read_u32_le(binding)]=0'),
 ('weights[dst+k]=b[start+k]','weights[dst+k]=b[start]'),
 ('if old_stride>stride','if old_stride<stride'),
 ('remaining: as_u64(spans[6]-40)','remaining: as_u64(spans[6]-39)'),
 ('part>=(spans[10]-spans[9])/8 or bytes.len','part>(spans[10]-spans[9])/8 or bytes.len'),
 ('or bytes.len<80: return 1','or bytes.len<89: return 1'),
 ('weight= -1.0','weight= -2.0'),
 ('p: 68, v: f32_to_bits','p: 64, v: f32_to_bits'),
 ('p: 72, v: f32_to_bits','p: 68, v: f32_to_bits'),
 ('p: 76, v: 0','p: 76, v: 1'),
]
mutations += [
 ('if cull: at=gd_copy','if not cull: at=gd_copy'),
 ('src: b"animated_front_"','src: b"animated_front"'),
 ('src: b"animated_both_"','src: b"broken_both_"'),
 ('if depth==0: return i+1','if depth==0: return i'),
 ('to: b"animated_vertex"','to: b"animated_vertices"'),
 ('to: b"@builtin(vertex_index) vertex: u32,','to: b"@builtin(vertex_index) vertex: i32,'),
 ('to: b"exact_world(pose, deformation.position)"','to: b"exact_world(pose, at)"'),
 ('to: b"deformation.normal * vec3f"','to: b"normal * vec3f"'),
 ('to: b"out.animated_mirror = deformation.mirror;','to: b"out.animated_mirror = 0u;'),
 ('if cull: return gd_replacen','if not cull: return gd_replacen'),
 ('src: b"fn "','src: b"fn_"'),
 ('cull: i==1','cull: i==0'),
 ('src: deform)','src: b"")'),
 ('entry: b"lit_cutout", used: n','entry: b"lit_blended", used: n'),
 ('entry: b"lit_depth", used: n','entry: b"lit_other", used: n'),
 ('a: rows.tail(node*12)','a: rows.tail((node+1)*12)'),
 ('let joint=count+as_u32(b[weight+i])','let joint=as_u32(b[weight+i])'),
 ('let scale=ga_float(b:, p: weight+4+i*4)','let scale=ga_float(b:, p: weight+4)'),
 ('dst[j]=dst[j]+p[j]*scale','dst[j]=dst[j]-p[j]*scale'),
 ('if x<bounds[0]','if x>bounds[0]'),
 ('if y<bounds[1]','if y>bounds[1]'),
 ('if x>bounds[2]','if x<bounds[2]'),
 ('if y>bounds[3]','if y<bounds[3]'),
 ('bounds[4]=bounds[4]+f32_from_bits','bounds[4]=bounds[4]-f32_from_bits'),
 ('rows.len/12<count+b.read_u32_le(16)','rows.len/12<=count+b.read_u32_le(16)'),
 ('let code=g3_animation_project(world:, local:', 'let code=g3_animation_project(world: rows, local:'),
]
mutations += [
 ('if row[i]<wanted[i]','if row[i]>wanted[i]'),
 ('if row[i]>wanted[i]','if row[i]<wanted[i]'),
 ('if cmp==0: cmp=base_compare(a: text, b: key)','if cmp==0: cmp=base_compare(a: key, b: text)'),
 ('if cmp<0: left=mid+1','if cmp>0: left=mid+1'),
 ('(as_u64(left)<<32)|as_u64(right)','(as_u64(left)<<31)|as_u64(right)'),
 ('if current>=live: return g3_anim_refuse(1)','if current>live: return g3_anim_refuse(1)'),
 ('free[count]=current','free[count]=0'),
 ('if previous!=model: action=3','if previous==model: action=3'),
 ('detail: 4, completed: as_u64(capacity)+as_u64(model)','detail: 4, completed: as_u64(capacity)'),
 ('if model>=0xffffffff-capacity','if model>0xffffffff-capacity'),
 ('overrides: modifiers or has_row','overrides: modifiers and has_row'),
 ('or not same_payload','or same_payload'),
 ('or old_word!=word','or old_word==word'),
 ('if has: return 2','if has: return 1'),
 ('if has: return 1','if has: return 3'),
 ('if rows[i*stride]<key','if rows[i*stride]<=key'),
 ('if have==wanted','if have!=wanted'),
 ('or (not known and groups==deadlines.len/2)','or (not known and groups!=deadlines.len/2)'),
 ('deadlines[p*2+1]+=1','deadlines[p*2+1]+=2'),
 ('deadlines[p*2]=scope','deadlines[p*2]=0'),
 ('deadlines[p*2+1]=1','deadlines[p*2+1]=2'),
 ('playing[at]=as_u64(slot)','playing[at]=as_u64(n)'),
 ('if deadlines[p*2+1]==1','if deadlines[p*2+1]==0'),
 ('else: deadlines[p*2+1]-=1','else: deadlines[p*2+1]+=1'),
 ('playing[i]=playing[i+1]','playing[i]=playing[i]'),
 ('if dirty: return true','if dirty: return false'),
 ('if deadlines[0]==0: return true','if deadlines[0]==0: return false'),
 ('let key=as_u64(view)+1','let key=as_u64(view)'),
 ('if slot<capacity: return 0','if slot<=capacity: return 0'),
 ('op==3 and available and pending','op==3 and not available and pending'),
 ('if n<20: n=20','if n<20: n=19'),
 ('detail: 0x000d000c','detail: 0x000c000d'),
 ('vertex.len==12 and vertex.eq_at','vertex.len==13 and vertex.eq_at'),
 ('if ready and mapped: action','if ready or mapped: action'),
 ('if view_ids[i]==key: return i','if view_ids[i]!=key: return i'),
]
mutations += [
 ('if not warm: return G3Progress','if warm: return G3Progress'),
 ('let sum=total+%frame_bytes','let sum=total-%frame_bytes'),
 ('if n>=loops: return G3Progress','if n>loops: return G3Progress'),
 ('u32_to_f64(n%100))/100.0','u32_to_f64(n%101))/100.0'),
 ('if stage>=3: return g3_anim_refuse','if stage>3: return g3_anim_refuse'),
 ('detail: 260, completed: 200704','detail: 259, completed: 200704'),
 ('remaining: 40960+49152*2+768','remaining: 40960+49152*2+767'),
 ('or commands.len<260: return g3_anim_refuse(2)','or commands.len<260: return g3_anim_refuse(3)'),
]
mutations += [
 ('at==handles.len or handles[at]!=handle','at==handles.len or handles[at]==handle'),
 ('if paired or turned','if paired and turned'),
 ('next=revision+%1','next=revision+%2'),
 ('if turned: bits=bits|2','if not turned: bits=bits|2'),
 ('if paired and loaded: bits','if paired or loaded: bits'),
 ('if clear: return g3_anim_refuse(0)','if not clear: return g3_anim_refuse(0)'),
 ('if not weights: written=count/48','if weights: written=count/48'),
 ('remaining: second+as_u64(rows)','remaining: second+as_u64(rows)+1'),
 ('if scope!=owner: return 0','if scope==owner: return 0'),
 ('if socket: return 0','if not socket: return 0'),
 ('if side==0 and previous==0','if side==0 or previous==0'),
 ('if not ready or node>=count','if not ready or node>count'),
 ('if models[at]==target: return at','if models[at]!=target: return at'),
 ('if target==0xffffffff: return 0xffffffff','if target!=0xffffffff: return 0xffffffff'),
 ('if b.len<52: return g3_anim_refuse(820)','if b.len<52: return g3_anim_refuse(823)'),
 ('as_u64(first)+as_u64(b.read_u32_le(48))','as_u64(first)+as_u64(b.read_u32_le(16))'),
 ('if stride!=0 and slots>134217728/48/as_u64(stride)','if stride!=0 and slots>0'),
 ('remaining: revision+%1','remaining: revision+%2'),
 ('if sockets and lamps: return 1','if sockets or lamps: return 1'),
 ('if registered: return 2','if not registered: return 2'),
]

mutations += [
 ('gd_fnv1a(b"Animate")','gd_fnv1a(b"animate")'),
 ('name: b"Animate", edit dst:', 'name: b"animate", edit dst:'),
]

mutations += [
 ('if b.len<40: return g3_anim_refuse(820)','if b.len<=40: return g3_anim_refuse(820)'),
 ('slots>134217728/48/as_u64(stride)','slots>=134217728/48/as_u64(stride)'),
 ('as_u64(b.read_u32_le(48))>134217724/20','as_u64(b.read_u32_le(48))>=134217724/20'),
]

mutations += [
 ('if lo<hi and row.len!=0:', 'if lo<=hi and row.len!=0:'),
 ('if live>capacity or count>live or count>free.len:', 'if false:'),
 ('if live>capacity or count>live or count>free.len:', 'if live>capacity and count>live or count>free.len:'),
 ('if live>capacity or count>live or count>free.len:', 'if live>capacity or count>live and count>free.len:'),
 ('count>live or count>free.len:', 'count>=live or count>free.len:'),
 ('count>live or count>free.len:', 'count>live or count>=free.len:'),
 ('n>playing.len or groups>deadlines.len/2', 'false'),
 ('not known or deadlines[p*2+1]==0', 'false'),
]


mutations.extend([
 ('wanted.len!=5 or (row.len!=0 and row.len!=5)', 'wanted.len!=5 and (row.len!=0 and row.len!=5)'),
 ('if op==2 and present: return 3', 'if op==2 or present: return 3'),
])
mutations.append(('if deadlines[p*2+1]>=0xffffffff:', 'if false:'))
