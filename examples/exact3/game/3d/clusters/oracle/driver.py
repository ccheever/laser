from pathlib import Path
import shutil

base=Path('clusters/oracle').resolve()

def harvest(run,work,src,flags,update):
    tests=(src/'lamps/tests.rs').read_text()
    calls=tests[tests.index('fn point_sample_includes_range_incidence_and_distance_floor'):].replace('#[test]','')
    (work/'calls.rs').write_text(calls)
    shutil.copy(base/'reference.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'reference.rs','-o','lighting')
    run('./lighting')
    rows=(work/'lux.bin').read_bytes()
    path=base/'lux.hex'
    if update: path.write_text(''.join(rows[i:i+80].hex()+'\n' for i in range(0,len(rows),80)))
    assert rows==bytes.fromhex(path.read_text()),'stock illuminance drift'

    slack_reference(run,work,src,flags,update)
    page_reference(run,work,src,flags,update)
    grid_reference(run,work,src,flags,update)
    batch_reference(run,work,src,flags,update)

def slack_reference(run,work,src,flags,update):
    tests=src.parent/'tests'
    stock=(tests/'cluster_slack.rs').read_text()
    body=stock[stock.index("/// f32's unit roundoff."):stock.index('/// The submitted shader text')]
    body+=stock[stock.index('fn short('):].split('#[test]')[0]
    # Observe the input to each law, and every call the original floating
    # point test makes, including the first failing seeded sample.
    body=body.replace('let e = tolerance(eye, p, r);','let e = tolerance(eye, p, r); record(eye,p,r,e);')
    body=body.replace('let lost = window(p, r, world) as f64;', 'let lost = window(p, r, world) as f64; sample(lost as f32,at,r);')
    (work/'original_slack.rs').write_text(body)
    shutil.copy(tests/'grid_scene/slices.rs',work)
    shutil.copy(base/'slack.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'slack.rs','-o','slack')
    run('./slack')
    raw=(work/'slack.bin').read_bytes()
    path=base/'slack.hex'
    if update: path.write_text(''.join(raw[i:i+128].hex()+'\n' for i in range(0,len(raw),128)))
    assert raw==bytes.fromhex(path.read_text()),'stock tolerance drift'

def exports(src):
    text=(src.parent/'examples/clusters_wasm.rs').read_text()
    # Native pointers are wider. Observe the owned bytes immediately
    # before the Wasm-specific leak, preserving both framing loops.
    text=text[text.index('#[no_mangle]'):]
    text=text.replace('pub extern "C" fn lit3d_frames() -> u32','fn lit3d_frames() -> Vec<u8>')
    text=text.replace('Box::leak(out.into_boxed_slice()).as_ptr() as usize as u32','out')
    return text.replace('#[no_mangle]','')

def page_reference(run,work,src,flags,update):
    (work/'original_page.rs').write_text(exports(src))
    shutil.copy(base/'page.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'page.rs','-o','page')
    run('./page')
    for name in ('readings','framing'):
        raw=(work/(name+'.bin')).read_bytes()
        path=base/(name+'.hex')
        if update: path.write_text(''.join(raw[i:i+80].hex()+'\n' for i in range(0,len(raw),80)))
        assert raw==bytes.fromhex(path.read_text()),'stock '+name+' drift'

def grid_reference(run,work,src,flags,update):
    grid=(src/'clusters.rs').read_text()
    lamps=(src/'lamps.rs').read_text()
    counts=lamps[lamps.index('pub struct ClusterWork {'):].split('}',1)[0]+'}'
    (work/'original_grid.rs').write_text('#[derive(Clone,Copy,Default)]\n'+counts+'\n'+grid[grid.index('pub(crate) const CELLS'):])
    shutil.copy(base/'project.rs',work)
    shutil.copy(base/'live.rs',work)
    shutil.copy(base/'poses.rs',work)
    macro=lamps[lamps.index('macro_rules! frame_light'):lamps.index('// The ordinary frame')]
    body=lamps[lamps.index('                    if before != now'):lamps.index('                    let mut light = frame_light!')]
    (work/'original_pose.rs').write_text(macro+'impl Harness {fn interpolate(&self,before:Pose,now:Pose,at:&When,out:&mut Motion)->Pose {\n'+body+'pose }}\n')
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','debug-assertions=yes',*flags,'project.rs','-o','project')
    run('./project')
    rows=(work/'projection.bin').read_bytes()
    path=base/'projection.hex'
    if update: path.write_text(''.join(rows[i:i+408].hex()+'\n' for i in range(0,len(rows),408)))
    assert rows==bytes.fromhex(path.read_text()),'stock projection drift'

    for name in ['grid','nearest','poses']:
        rows=(work/(name+'.bin')).read_bytes()
        path=base/(name+'.hex')
        if update: path.write_text(''.join(rows[i:i+80].hex()+'\n' for i in range(0,len(rows),80)))
        assert rows==bytes.fromhex(path.read_text()),'stock '+name+' drift'

def cases(info,literal):
    data=bytes.fromhex((base/'lux.hex').read_text())
    count,extra=divmod(len(data),80)
    assert count and not extra
    info['vectors']={'illuminance':count}
    code=(base/'tests.lsrk').read_text()
    for i in range(0,count,20):
        chunk=data[i*80:(i+20)*80]
        name='G3_LUX_'+str(i)
        code+='\n'+literal(name,chunk)+f'''@export_abi
pub fn test_g3_lux_{i}() -> bool:
	facets fuel
	for i in 0..<{len(chunk)//80}:
		if not g3_test_lux({name}.tail(i*80)): return false
	return true
'''
    code+='\n'+(base/'projection.lsrk').read_text()
    rows=bytes.fromhex((base/'projection.hex').read_text())
    n,extra=divmod(len(rows),408)
    assert n and not extra
    info['vectors']['projection']=n
    for i in range(0,n,8):
        chunk=rows[408*i:408*(i+8)]
        name='G3_PROJECTION_'+str(i)
        code+='\n'+literal(name,chunk)+f"""@export_abi
pub fn test_g3_projection_{i}() -> bool:
	facets fuel
	for i in 0..<{len(chunk)//408}:
		if not g3_test_projection({name}.tail(i*408)): return false
	return true
"""
    grid=bytes.fromhex((base/'grid.hex').read_text())
    nearest=bytes.fromhex((base/'nearest.hex').read_text())
    info['vectors'].update(grid=int.from_bytes(grid[:4],'little'),nearest=1)
    code+='\n'+literal('G3_GRID_TRACE',grid)+literal('G3_NEAREST_TRACE',nearest)
    code+=(base/'grid.lsrk').read_text()
    batches=bytes.fromhex((base/'batch.hex').read_text())
    info['vectors']['lamp_admission']=int.from_bytes(batches[24:28],'little')
    code+='\n'+literal('G3_LAMP_BATCH',batches)+(base/'batch.lsrk').read_text()
    index=bytes.fromhex((base/'index.hex').read_text())
    info['vectors']['lamp_updates']=int.from_bytes(index[:4],'little')
    code+='\n'+literal('G3_LAMP_INDEX',index)+(base/'index.lsrk').read_text()
    poses=bytes.fromhex((base/'poses.hex').read_text())
    count,extra=divmod(len(poses),316)
    assert count and not extra
    info['vectors']['lamp_poses']=count
    tile=bytes.fromhex((base/'tiles.hex').read_text())
    info['vectors']['tiles']=(len(tile)-32)//8
    code+='\n'+literal('G3_LAMP_TILES',tile)+(base/'poses.lsrk').read_text()
    for i in range(0,count,16):
        name='G3_LAMP_POSE_'+str(i)
        chunk=poses[316*i:316*(i+16)]
        code+='\n'+literal(name,chunk)+f"""@export_abi
pub fn test_g3_pose_{i}() -> bool:
	facets fuel
	for j in 0..<{len(chunk)//316}:
		if not g3_test_lamp_pose({name}.tail(j*316)): return false
	return true
"""
    for fixture,name in [('manager','G3_MANAGEMENT'),('reports','G3_PLACED'),('local_shader','G3_LOCAL_SHADER')]:
        raw=bytes.fromhex((base/(fixture+'.hex')).read_text())
        code+='\n'+literal(name,raw)
    code+=(base/'manager.lsrk').read_text()
    info['vectors'].update(registration=1,reports=64,view_edits=11,lamp_counters=8,local_shaders=8)
    raw=bytes.fromhex((base/'slack.hex').read_text())
    assert len(raw)==185*128
    info['vectors'].update(slack_lights=185,slack_samples=183*21+1)
    code+='\n'+literal('G3_LOSS',raw)+(base/'slack.lsrk').read_text()
    for name in ('readings','framing'):
        code+='\n'+literal('G3_'+name.upper(),bytes.fromhex((base/(name+'.hex')).read_text()))
    info['vectors'].update(cpu_loops=5,framed_outputs=2)
    code+=(base/'page.lsrk').read_text()
    return code

mutations=[
    ('d2==zero or d2>=r2','d2==zero and d2>=r2'),
    ('let floor2: f32=0.0001\n\tvar denom','let floor2: f32=0.0002\n\tvar denom'),
    ('let window=one-ratio*ratio','let window=one-ratio'),
    ('weight*incident*cone','weight*cone'),
    ('cosine>=inner','cosine>inner'),
    ('if inner<=outer','if inner<outer'),
    ('if spot: cone','if not spot: cone'),
    ('three-two*t','three-t'),
    ('lamp.blue)*intensity','lamp.green)*intensity'),
    ('dst.len<3','dst.len<=3'),
]


mutations.extend([
    ('dst[11]=outer','dst[11]=inner'),
    ('near*two>far','near*two<far'),
    ('near+(far-near)*j/steps','near+(far-near)*j'),
    ('dst[12+i]=splits[i]','dst[12+i]=0'),
    ('if d+r<near:','if d+r<=near:'),
    ('d-r<=near: return result','d-r<near: return result'),
    ('if high<zero or low>n:','if high<=zero or low>=n:'),
    ('if axis==1:', 'if axis==0:'),
    ('if p[0]==1 and z==23:', 'if p[0]==1 and z==22:'),
    ('if outer>=zero and d2>zero:', 'if outer>=zero and d2<zero:'),
    ('peak*f32_from_bits(light[7])','peak*f32_from_bits(light[6])'),
])

mutations.extend([
    ('if add: state[index]', 'if not add: state[index]'),
    ('if keys[j-1]>=score:', 'if keys[j-1]>score:'),
    ('if j>15: j=15','if j>15: j=14'),
    ('if len>15:', 'if len>18:'),
    ('(indices[i]<<(((i+1)%4)*8))','(indices[i]<<(((i+1)%4)*4))'),
    ('start: 30, values: splits','start: 29, values: splits'),
    ('if force: bits=0xffffffff','if not force: bits=0xffffffff'),
    ('offset: 160+cell*16','offset: 164+cell*16'),
    ('runs[j]=runs[j]+4','runs[j]=runs[j]+8'),
    ('if b.x1!=0:', 'if b.x1==0:'),
    ('order[n+order[a]]<=order[n+order[b]]','order[n+order[a]]<order[n+order[b]]'),
])

def batch_reference(run,work,src,flags,update):
    stock=(src/'lamps.rs').read_text()
    producer=(src/'producer.rs').read_text()
    constants='\n'.join(line for line in producer.splitlines() if line.startswith(('pub(crate) const LAMP_PART:', 'pub(crate) const SPOT_PART:')))
    key=stock[stock.index('pub(crate) const CLASS:'):stock.index('#[derive(Default)]')]
    sync=stock[stock.index('    fn sync(&mut self, c:'):stock.index('    lamp_frame!(frame);')]
    (work/'original_sync.rs').write_text('mod producer {\n'+constants+'\n}\n'+key+'impl Lamps {\n'+sync+'\n}\n')
    shutil.copy(base/'batch.rs',work)
    shutil.copy(base/'index.rs',work)
    shutil.copy(base/'tiles.rs',work)
    shutil.copy(base/'manager.rs',work)
    shutil.copy(src/'text.rs',work/'original_text.rs')
    shutil.copy(src/'clusters.wgsl',work)
    def between(a,b): return stock[stock.index(a)+len(a):stock.index(b,stock.index(a)+len(a))]
    counts=between('/// Development counts since the last reset; no clock is a verdict.','type SocketPose')
    register=between('    register: |r| {','    },\n    sync:')
    report=between('    report: |p, v| {','    },\n    forget:')
    shader=between('    text: |lamps, text| {','    },\n    report:')
    view=between('            let n = self\n                .views','            let force = out.fresh();')
    add=between('                let work = self.views[n].1.work;', '            }\n        }\n    };')
    forget=between('    forget: |s, v| ', ',\n};')
    grid=(src/'clusters.rs').read_text()
    cells=grid[grid.index('pub(crate) const CELLS:'):].splitlines()[0]
    (work/'original_control.rs').write_text(counts+cells+'''
fn register_lights(r:&mut Registrar) {'''+register+'''}
fn report_light(p:&Posed,v:&ViewMath)->Option<Placed>{'''+report+'''}
fn lamp_shader(lamps:&Manager,text:&mut String){'''+shader+'''}
fn forget_view(s:&mut Manager,v:ViewId){'''+forget+'''}
impl Manager{
    fn view(&mut self,at:&At)->usize{let n=self.views'''+view+'''n}
    fn append(&mut self,work:ClusterWork,out:&Output){'''+add+'''}
}
''')
    body=stock[stock.index('                    if !self.shadow_tiles.is_empty()'):stock.index('                    lights.push(light);')]
    (work/'original_tile.rs').write_text('impl Atlas {fn lookup(&self,scope:&Option<ViewId>,owner:&Owner,part:&u32,light:&mut LitRow){\n'+body+'}}\n')
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','debug-assertions=yes',*flags,'batch.rs','-o','batch')
    run('./batch')
    rows=(work/'batch.bin').read_bytes()
    path=base/'batch.hex'
    if update: path.write_text(''.join(rows[i:i+80].hex()+'\n' for i in range(0,len(rows),80)))
    assert rows==bytes.fromhex(path.read_text()),'stock lamp batch drift'
    rows=(work/'tiles.bin').read_bytes()
    path=base/'tiles.hex'
    if update: path.write_text(rows.hex()+'\n')
    assert rows==bytes.fromhex(path.read_text()),'stock atlas lookup drift'

    for name in ['manager','local_shader','reports']:
        rows=(work/(name+'.bin')).read_bytes()
        path=base/(name+'.hex')
        if update: path.write_text(''.join(rows[i:i+80].hex()+'\n' for i in range(0,len(rows),80)))
        assert rows==bytes.fromhex(path.read_text()),'stock '+name+' drift'

    rows=(work/'index.bin').read_bytes()
    path=base/'index.hex'
    if update: path.write_text(''.join(rows[i:i+80].hex()+'\n' for i in range(0,len(rows),80)))
    assert rows==bytes.fromhex(path.read_text()),'stock lamp index drift'


mutations.extend([
    ('gd_fnv1a(b"Lamp")','gd_fnv1a(b"lamp")'),
    ('if not sockets: return 4','if sockets: return 4'),
    ('if v>=one: return 255','if v>=one: return 254'),
    ('g3_cluster_float(candidate)<=x', 'g3_cluster_float(candidate)<x'),
    ('if not g3_values_nonnegative(values[j])','if not g3_values_finite(values[j])'),
    ('f32_from_bits(inner)<outer and outer<=right', 'f32_from_bits(inner)<=outer and outer<=right'),
    ('outer<=right): return 2', 'outer<right): return 2'),
    ('gm_cos(f32_from_bits(requests[at+6]))','gm_cos(f32_from_bits(requests[at+7]))'),
])

mutations.extend([
    ('if n<m: return 0','if n<m: return 2'),
    ('if bank[at+7]<key[7]','if bank[at+7]>key[7]'),
    ('bank[0]>64 and bank[1]*4<=bank[0]','bank[0]>=64 and bank[1]*4<=bank[0]'),
    ('bank[1]*4<=bank[0]', 'bank[1]*4<bank[0]'),
    ('bank[at]=old+i+1','bank[at]=old+i'),
    ('bank[old+17]=dst','bank[old+17]=0'),
    ('actions[i]=1','actions[i]=0'),
])

mutations.extend([
    ('bank[at+2]!=view','bank[at+2]==view'),
    ('(bank[at+13]&0x7fffffff)==0','bank[at+13]==0'),
])

mutations.extend([
    ('if t<one:\n\t\tfor i in 0..<10:', 'if t<=one:\n\t\tfor i in 0..<10:'),
    ('if tick:\n\t\tfor i in 0..<10:', 'if not tick:\n\t\tfor i in 0..<10:'),
    ('edit dst: end.as_mut_slice())','edit dst: start.as_mut_slice())'),
    ('if response==1: return 2', 'if response==1: return 1'),
    ('light[13]=key[8]', 'light[13]=key[9]'),
    ('if cmp==0: hi=mid', 'if cmp==2: hi=mid'),
])

mutations.extend([
    ('if i==4: return 160+G3_GRID_CELLS*16','if i==4: return 156+G3_GRID_CELLS*16'),
    ('name: b"Spot", edit dst:', 'name: b"spot", edit dst:'),
    ('if (sort>>56)!=as_u64', 'if (sort>>55)!=as_u64'),
    ('dst[3]=f32_to_bits(y+one)', 'dst[3]=f32_to_bits(y-one)'),
    ('ids[j]=ids[j+1]', 'ids[j]=ids[j]'),
    ('if fresh or seed.tag==1', 'if fresh and seed.tag==1'),
    ('if count>256: return 256', 'if count>256: return 257'),
    ('total.visited+delta.visited+instances','total.visited+delta.visited'),
    ('if local>=0xffffffff-source: return 0xffffffff', 'if local>=0xffffffff-source: return 0'),
    ('pat: b"var c = m[1].rgb;"', 'pat: b"var c = M[1].rgb;"'),
    ('if seed.tag==6:', 'if seed.tag==7:'),
    ('l.colour.w * l.colour.w * weight")','l.colour.w * weight")'),
])

mutations.append(('return g3_cluster_max(a: one-ratio*ratio, b: zero)', 'return g3_cluster_max(a: one-ratio, b: zero)'))


mutations.extend([
    ('s[5]=0x3f800000', 's[5]=0x3f000000'),
    ('s[6]=s[6]+%bytes', 's[6]=bytes'),
    ('g3_cluster_float(s[4]%100)', 'g3_cluster_float(s[4]%99)'),
    ('if prior==0: used=4', 'if prior==0: used=8'),
    ('dst[i]=as_u8((end-4)', 'dst[i]=as_u8((end-3)'),
])

mutations.append(('s[0]=value+1', 's[0]=value'))

mutations.append(('if not enabled or tag>7', 'if not enabled or tag>=7'))

mutations.extend([
    ('row.len<28 or dst.len<22','row.len<=28 or dst.len<22'),
    ('let e=(g3_cluster_extent(row)+g3_cluster_extent(row.tail(12))+r)/scale',
     'let e=(g3_cluster_extent(row)+g3_cluster_extent(row.tail(12)))/scale'),
    ('if e>=r: return 0','if e<r: return 0'),
    ('if e>=r: return 0','if e>r: return 0'),
    ('if short: window=g3_cluster_max','if not short: window=g3_cluster_max'),
    ('if gap==1: s=r-e*half','if gap==1: s=r-e'),
])
