from pathlib import Path
import re,shutil,struct
base=Path('models/oracle').resolve()

def harvest(run,work,src,flags,update):
    (work/'producer').mkdir(exist_ok=True)
    shutil.copy(src/'encode.rs',work)
    source=(src/'model_look.rs').read_text()
    fields=re.findall(r'(?m)^    (\w+): u\d+,',source.split('pub(crate) struct ModelFx {')[1].split('}')[0])
    assert len(fields)==14 and fields[-1]=='grow_start'
    words=['self.'+k+' as u32' for k in fields]+['(self.grow_start>>32) as u32','0u32']
    (work/'look.rs').write_text(source+'\nimpl ModelFx { pub fn observe(&self, dst:&mut Vec<u8>) {for w in ['+
                                ','.join(words)+'] {dst.extend(w.to_le_bytes());}}}\n')
    source=(src/'models.rs').read_text()
    (work/'pool.rs').write_text(source[source.index('fn pool('):source.index('impl ModelAssets {')])
    setup=(src.parent/'tests/model_setup/mod.rs').read_text()
    (work/'setup.rs').write_text(setup+'\npub fn input(layer:u32)->Vec<u8>{catalogue(layer)}\n')
    lib=(src/'lib.rs').read_text()
    (work/'material.rs').write_text(lib[lib.index('pub struct Material {'):lib.index('/// Parameters one solid draws')])
    shutil.copy(base/'sync.rs',work)
    m=(src/'models.rs').read_text()
    producer=(src/'producer.rs').read_text()
    consts='\n'.join(re.findall(r'(?m)^(?:pub\(crate\) )?const (?:NO_CAST|MIRRORED|STAND_PART|SPOT_PART|OWN|SHAPE|CLASS): .*?;',producer+'\n'+m))
    original=consts+'\n'+m[m.index('impl State {'):m.index('pub type Waiting')]+m[m.index('const TURNED:'):m.index('impl ModelAssets {',m.index('const TURNED:'))]
    original+=m[m.index('fn count(a: &Attached<()>'):m.index('impl ModelAssets {',m.index('fn sync_parts('))]
    original+=m[m.index('pub(super) fn patch_mip_bias('):]
    start=m.index('pub fn socket(&self, model: Model,')
    original+='\nimpl Assets {\n'+m[start:m.index('\n            }',start)]+'\n}\n}\n'
    (work/'rigid.rs').write_text(original)
    shutil.copy(base/'transport.rs',work)
    source=(src/'model_arrival.rs').read_text()
    (work/'original_arrival.rs').write_text(source.replace('use exact_game_render_core::Renderer;', 'use super::Renderer;')+'\npub(super) fn observe(s:&Shelf,r:&ModelRecord,idx:u32)->[u8;PAYLOAD]{material_payload(s,r,idx,&r.material(idx).unwrap()).unwrap()}\n')
    source=(src.parent/'tests/compressed_models.rs').read_text()
    (work/'inputs.rs').write_text(source[source.index('const ASTC_WHITE_BLOCK'):source.index('#[test]')])
    shutil.copy(base/'assets.rs',work)
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','debug-assertions=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    for name in ['look','pools','catalogues','setup','mesh','pixels','scene','payload','factors','rigid','frames','socket','mip_before','mip_after','transfers']:
        data=(work/(name+'.bin')).read_bytes()
        path=base/(name+'.hex')
        if update: path.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(path.read_text()),'models drift in '+name

def cases(info,literal):
    code=''
    info['vectors']={}
    for name,count,stride in [('look',320,256),('pools',72,48),('catalogues',90,0),('setup',1,8),('mesh',1,0),('pixels',1,0),('scene',1,156),('payload',1,128),('factors',32,524),('rigid',384,64),('frames',2,0),('socket',1,304),('mip_before',1,0),('mip_after',1,0),('transfers',6,0)]:
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if stride: assert len(data)==count*stride
        code+=literal('G3_MODEL_'+name.upper(),data)
        info['vectors'][name]=count
    code+='\n'+(base/'models.lsrk').read_text()+'\n'+(base/'arrival.lsrk').read_text()+'\n'
    pos=0
    for tag in range(6):
        code+=f'\n@export_abi\npub fn test_g3_model_trace_{tag}() -> bool:\n\tfacets fuel\n\treturn g3_test_model_transfer(tag: {tag}, offset: {pos})\n'
        steps=struct.unpack_from('<I',data,pos)[0]
        pos+=4
        for _ in range(steps):
            pos+=48*(1+struct.unpack_from('<I',data,pos+16)[0])
    assert pos==len(data)
    # The maps harvest records a valid device command unavailable to web clients.
    code+=literal('G3_MODEL_NATIVE',bytes.fromhex((base.parents[1]/'maps/oracle/native.hex').read_text()))
    info['vectors']['native']=1
    return code+'\n'+(base/'sync.lsrk').read_text()+'\n'

mutations=[]
mutations += [
 ('model:, material: 0, override_row: factors','model:, material: 1, override_row: factors'),
 ('v.material=index','v.material=0'),
 ('v.stand_in=solid','v.stand_in=0'),
 ('v.mask=v.mask|tag','v.mask=tag'),
 ('v.base_b=c','v.base_b=b'),
 ('v.emissive_g=b','v.emissive_g=a'),
 ('tag==2: v.metallic=a','tag==2: v.metallic=b'),
 ('tag==4: v.roughness=a','tag==4: v.roughness=b'),
 ('flags: 0, fx_mode: 0','flags: 2, fx_mode: 0'),
 ('if bits>0x7f800000: return 0','if bits>=0x7f800000: return 0'),
 ('if x>high: x=high','if x>high: x=0.0'),
 ('scaled=f32_to_bits(x*scale)','scaled=f32_to_bits(x+scale)'),
 ('v.grow_start=track.start_tick','v.grow_start=0'),
 ('v.grow_to_u16=g3_model_fixed(bits: track.to_scale','v.grow_to_u16=g3_model_fixed(bits: track.from_scale'),
 ('v.flags=v.flags&0xfffffeff','v.flags=v.flags&0xffffffef'),
 ('v.flags=v.flags|128','v.flags=v.flags|64'),
 ('v.fx_mode=as_u8(b)','v.fx_mode=0'),
 ('v.rim_u8=as_u8(g3_model_fixed(bits: a, high: 2.0','v.rim_u8=as_u8(g3_model_fixed(bits: a, high: 1.0'),
 ('if a<0x7f800000: v.translucency_u8','if a<=0x7f800000: v.translucency_u8'),
 ('if (v.flags&256)==0: detail=1','if (v.flags&256)!=0: detail=1'),
 ('end=v.grow_start+as_u64(v.grow_dur)','end=v.grow_start'),
 ('v.fx_strength_u8>0: detail','v.fx_strength_u8>=0: detail'),
 ('(v.flags&639)!=0','(v.flags&127)!=0'),
 ('if dst.len<32: return false','if dst.len<=32: return false'),
 ('for i in 0..<32: dst[i]=0','for i in 0..<31: dst[i]=0'),
 ('dst[11]=0xbf800000','dst[11]=0x3f800000'),
 ('(over.mask&128)>>6','(over.mask&128)>>5'),
 ('dst[16]=f32_to_bits(g3_model_float(first_row))','dst[16]=first_row'),
 ('dst[21]=as_u32(v.grow_start>>32)','dst[21]=as_u32(v.grow_start>>31)'),
 ('dst[23]=f32_to_bits(g3_model_float(v.grow_from_u16)*0.001)','dst[23]=f32_to_bits(g3_model_float(v.grow_from_u16)*0.01)'),
 ('v.fx_strength_u8))/127.5','v.fx_strength_u8))/255.0'),
 ('dst[13]=f32_to_bits(g3_model_float(as_u32(v.clearcoat_u8))/255.0)','dst[13]=0'),
 ('dst[25]=f32_to_bits(g3_model_float(v.dist_max_u16)*0.1)','dst[25]=f32_to_bits(g3_model_float(v.dist_min_u16)*0.1)'),
 ('flags=flags|1024','flags=flags|512'),
 ('dst[27]=f32_to_bits(g3_model_float(as_u32(v.translucency_u8))/255.0)','dst[27]=0'),
]
mutations += [
 ('if cls>2 or border>1: return 0xffffffff','if cls>=2 or border>1: return 0xffffffff'),
 ('if border==1: return cls','if border==0: return cls'),
 ('if i>=6 or layers>256','if i>6 or layers>256'),
 ('layers>256 or enc>3','layers>=256 or enc>3'),
 ('format=gd_Format_Astc8x8Unorm','format=gd_Format_Astc4x4Unorm'),
 ('if i<3: format+=1','if i<=3: format+=1'),
 ('256<<(i%3)','256<<(i%2)'),
 ('side=ga_block(enc)','side=1'),
 ('length=as_u64(ga_unit(enc))','length=0'),
 ('length=ga_chain_bytes(enc:, side:)','length=ga_level_bytes(enc:, side:)'),
 ('if enc>3 or dst.len<n','if enc>3 or dst.len<=n'),
 ('dst[0]=252','dst[0]=253'),
 ('dst[0]=192','dst[0]=193'),
 ('dst[8]=1\n\t\tfor i in 9','dst[8]=0\n\t\tfor i in 9'),
 ('if enc==3: return bc','if enc==3: return astc'),
 ('if code!=0: return g3_model_refuse(code)\n\tvar layers','if code!=0: return g3_model_refuse(837)\n\tvar layers'),
 ('total+=as_u64(w)*36','total+=as_u64(w)*35'),
 ('parts+=as_u64(cat.read_u32_le(p+56))','parts+=as_u64(cat.read_u32_le(p+60))'),
 ('if layer==0xffffffff: return g3_model_refuse(826)','if layer==0xffffffff: return g3_model_refuse(838)'),
 ('if layer>=256: return g3_model_refuse(838)','if layer>=255: return g3_model_refuse(838)'),
 ('layers[k]!=0 and enc[k]!=tag','layers[k]!=0 and enc[k]==tag'),
 ('if layer>=layers[k]: layers[k]=layer+1','if layer>layers[k]: layers[k]=layer+1'),
 ('if not omit_place and cat.read_u64_le(old+8)','if omit_place and cat.read_u64_le(old+8)'),
 ('completed: cat.read_u64_le(old)','completed: cat.read_u64_le(old+8)'),
 ('if not omit_caps and not g3_model_supported','if omit_caps and not g3_model_supported'),
 ('total+=as_u64(q.count)*q.offset','total+=q.offset'),
 ('if plan.len<required: return G3Progress','if plan.len<=required: return G3Progress'),
 ('remaining: as_u64(required-plan.len)','remaining: as_u64(required)'),
 ('plan[12]=mask','plan[12]=0'),
 ('plan[at+1]=first','plan[at+1]=0'),
 ('plan[at+2]=n','plan[at+2]=i'),
 ('entry[3]=349540','entry[3]=349539'),
 ('if i==3: entry[10]=255','if i==3: entry[10]=256'),
 ('if r.status==826: hash=gd_fnv','if r.status==838: hash=gd_fnv'),
 ('hash, data: b"E0838"','hash, data: b"E0839"'),
]

mutations += [
 ('return total>536870912','return total>=536870912'),
 ('if layer>=layers[k]: layers[k]=layer+1','if true: layers[k]=layer+1'),
]
mutations.append(('for i in 0..<4:\n\t\tentry[10]', 'for i in 0..<3:\n\t\tentry[10]'))
mutations += [
 ('if not registered: return g3_model_refuse(832)','if registered: return g3_model_refuse(832)'),
 ('if bound<256: return g3_model_refuse(838)','if bound<=256: return g3_model_refuse(838)'),
 ('state[13]*13)\n\tstate[16]','state[13]*12)\n\tstate[16]'),
 ('state[16]=as_u64(bound)','state[16]=0'),
 ('if moving: state[26]=1','if moving: state[26]=0'),
 ('state[27]=group','state[27]=0'),
 ('completed: pair[1], remaining: pair[0]','completed: pair[0], remaining: pair[1]'),
 ('status: code, detail: as_u32(state[14])','status: code, detail: 0'),
 ('completed: state[15], remaining: state[1]-state[2]','completed: 0, remaining: state[1]-state[2]'),
 ('if cmd==0: state[16]','if cmd==8: state[16]'),
 ('if cmd==1 and debug: state[22]','if cmd==1 and not debug: state[22]'),
 ('if cmd==2:\n\t\tstate[17]=0','if cmd==2:\n\t\tstate[17]=1'),
 ('state[28]=0','state[28]=1'),
 ('if fault==1 and last','if fault==1 and not last'),
 ('return as_u32(bound-written)','return as_u32(bound)'),
 ('if state[21]!=0: return g3_model_refuse(0)\n\tif state[20]!=0:', 'if state[21]!=0: return g3_model_refuse(4)\n\tif state[20]!=0:'),
 ('detail: 3, completed: state[20]-1','detail: 0, completed: state[20]-1'),
 ('if state[1]==state[2]: return G3Progress(status: 4, detail: 2','if state[1]!=state[2]: return G3Progress(status: 4, detail: 2'),
 ('completed: as_u64(idx), remaining: state[26]','completed: as_u64(idx), remaining: 0'),
 ('if current==slot: return mid','if current==slot: return 0xffffffff'),
 ('state[24]=as_u64(data.read_u32_le(16))','state[24]=0'),
 ('state[25]=as_u64(data.read_u32_le(24))','state[25]=0'),
 ('if i==0xffffffff: return g3_model_refuse(837)','if i==0xffffffff: return g3_model_refuse(832)'),
 ('or part>=(spans[3]-spans[2])/48','or part==0'),
 ('m.base_a=data.read_u32_le(p+12)','m.base_a=data.read_u32_le(p)'),
 ('m.emissive_b=data.read_u32_le(p+24)','m.emissive_b=data.read_u32_le(p+16)'),
 ('m.cutoff=data.read_u32_le(p+36)','m.cutoff=0'),
 ('let kind=(flags&3)*2+((flags>>2)&1)','let kind=(flags&3)*2'),
 ('if pic==0xffffffff: continue','if pic!=0xffffffff: continue'),
 ('if slot==0xffffffff: return g3_model_refuse(837)','if slot==0xffffffff: return g3_model_refuse(834)'),
 ('p: 48, v: f32_to_bits(g3_model_float(cls+1))','p: 48, v: f32_to_bits(g3_model_float(cls))'),
 ('((cls+1)<<12)|(layer<<4)|addr','((cls+1)<<12)|(layer<<3)|addr'),
 ('if j==1 or j==4:', 'if j==1:'),
 ('if data[p+44]!=0: word=', 'if data[p+44]==0: word='),
 ('if a<b: return a\n\treturn b','if a<b: return 0\n\treturn b'),
 ('room/36, b: vertices-first','room/37, b: vertices-first'),
 ('state[17]+=as_u64(n)*36','state[17]+=as_u64(n)*35'),
 ('state[18]=2\n\t\tstate[19]=0','state[18]=3\n\t\tstate[19]=0'),
 ('(room/24)*3','(room/25)*3'),
 ('state[17]+=as_u64(n)*8','state[17]+=as_u64(n)*7'),
 ('if room<128: return g3_model_refuse(4)','if room<=128: return g3_model_refuse(4)'),
 ('state[17]+=128','state[17]+=127'),
 ('op: 4, first: part, count: 1','op: 4, first: part, count: 0'),
 ('count>dst.len/2','count>=dst.len/2'),
 ('count>indices-first','count>=indices-first'),
 ('start+as_u64(count)*4>as_u64(data.len)','start+as_u64(count)*4>=as_u64(data.len)'),
 ('dst[count+j+1]=c','dst[count+j+1]=b'),
 ('(resident[word]&bit)!=0 and state[22]!=3','(resident[word]&bit)!=0 and state[22]==3'),
 ('if enc!=expected: return g3_model_refuse(836)','if enc==expected: return g3_model_refuse(836)'),
 ('resident[word]=resident[word]|bit','resident[word]=resident[word]&bit'),
 ('let width=(side+block-1)/block','let width=(side+block)/block'),
 ('let n=g3_model_min(a: room/unit','let n=g3_model_min(a: room/(unit+1)'),
 ('rect[3]=bx*block','rect[3]=bx'),
 ('rect[4]=by*block','rect[4]=by'),
 ('a: side-bx*block, b: n*block','a: side-bx*block, b: block'),
 ('a: side-by*block, b: block','a: side-by*block, b: 1'),
 ('state[17]+=as_u64(n*unit)','state[17]+=as_u64(n)'),
 ('if state[22]==2: state[28]=1','if state[22]==2: state[28]=0'),
 ('first: span[1]+at*unit','first: span[1]+at'),
 ('if not geometry: return g3_model_refuse(832)','if geometry: return g3_model_refuse(832)'),
 ('rect[0]=40+as_u32(q.completed)*36','rect[0]=40+as_u32(q.completed)*35'),
 ('rect[0]=indices+as_u32(q.completed)','rect[0]=as_u32(q.completed)'),
 ('if (unwritten&bit)==0: continue','if (unwritten&bit)==0 or i==1: continue'),
 ('state[17]+as_u64(n)>state[16]','state[17]+as_u64(n)>=state[16]'),
 ('op: 6, first: i, count: unwritten-bit','op: 6, first: i, count: 0'),
 ('state[21]=1','state[21]=0'),
 ('if culling and state[22]!=4: publish=1','if culling: publish=1'),
]
mutations += [
 ('state[13]>as_u64(transfers.len)','state[13]>as_u64(transfers.len)+1'),
 ('let animated=state[26]!=0','let animated=state[26]==0'),
 ('if cmd==1 and debug','if cmd==1 or debug'),
 ('if written>=bound: return 0','if written>=bound: return 1'),
 ('if current>slot: hi=mid','if current!=slot: hi=mid'),
 ('if dst.len<128 or spans.len<7','if dst.len<128 and spans.len<7'),
 ('pic>=(spans[6]-spans[5])/8','pic>(spans[6]-spans[5])/8'),
 ('if data.len<40 or count%3','if data.len<=40 or count%3'),
 ('plan.len<14 or unwritten>63','plan.len<14 or unwritten>=63'),
 ('plan.len<14 or unwritten>63:','plan.len<14 and unwritten>63:'),
 ('if state[20]!=0 or state[1]!=state[2]','if state[20]!=0 and state[1]!=state[2]'),
 ('bits<f32_to_bits(60000.0)','bits<=f32_to_bits(60000.0)'),
 ('bits==0x80000000 or bits<f32','bits==0x80000001 or bits<f32'),
 ('not g3_values_unit(over.base_b)','not g3_values_unit(over.base_a)'),
 ('not g3_values_unit(over.metallic)','not g3_values_unit(over.base_r)'),
 ('not g3_values_unit(over.roughness)','not g3_values_unit(over.base_g)'),
 ('material>=cat.read_u32_le','material>cat.read_u32_le'),
 ('if not g3_model_factors_valid(over)','if g3_model_factors_valid(over)'),
 ('return index.status==0 and ready','return index.status==0 or ready'),
 ('previous!=next: action=4','previous==next: action=4'),
 ('present and has_stand and not ready','present and has_stand and ready'),
 ('if i>=65536 or (stand','if i>65536 or (stand'),
 ('(stand and shape>=256)','(stand and shape>256)'),
 ('as_u64(i)<<40','as_u64(i)<<39'),
 ('bits=bits|0x0800000000000000','bits=bits|0x0400000000000000'),
 ('if stand: action=action|1','if stand: action=action|2'),
 ('else: action=action|2','else: action=action|1'),
 ('action=action|64','action=action|32'),
 ('class=class|8','class=class|4'),
 ('class=class|16','class=class|32'),
 ('if own: action=action|16','if own: action=action|8'),
 ('else: action=action|8','else: action=action|16'),
 ('if own: action=action|32','if own: action=action|8'),
 ('model>=16777216 or first','model>16777216 or first'),
 ('part>=16777216-first','part>16777216-first'),
 ('as_u64(first+part)<<32','as_u64(first+part)<<31'),
 ('if own: word=word|0x80000000','if own: word=word|0x40000000'),
 ('if part==0 and turned','if part==1 and turned'),
 ('detail: part+1, completed: sort','detail: part, completed: sort'),
 ('as_u32((class>>3)&3)*2','as_u32((class>>3)&3)'),
 ('if counts[i]==0xffffffff: return false','if counts[i]==0xffffffff: return true'),
 ('if counts[i]!=0: counts[i]-=1','if counts[i]>1: counts[i]-=1'),
 ('if omit or (class&0xe3)!=64','if omit or (class&0xe2)!=64'),
 ('as_u64(second^0x40000000)','as_u64(second|0x40000000)'),
 ('as_u32((sort>>40)&65535)','as_u32((sort>>41)&65535)'),
 ('(rows[mid]>>32)<key','(rows[mid]>>32)>key'),
 ('if n>=rows.len: return g3_model_refuse(2)','if n+1>=rows.len: return g3_model_refuse(2)'),
 ('rows[lo]=(key<<32)|1','rows[lo]=(key<<32)|2'),
 ('rows[j]=rows[j+1]','rows[j]=rows[j]'),
 ('if not ready or dst.len<16','if ready or dst.len<16'),
 ('nodes.len%80!=0','nodes.len%80==0'),
 ('if parent>=current','if parent!=current'),
 ('x=x+a*f32_from_bits(matrix[(j/4)*4+k])','x=x-a*f32_from_bits(matrix[(j/4)*4+k])'),
 ('remaining: visits+amount','remaining: visits'),
 ('if entries.len/2<n','if entries.len/2<=n'),
 ('as_u64(idx)*64+92>as_u64(cat.len)','as_u64(idx)*64+91>as_u64(cat.len)'),
 ('entries[2*i+1]=size','entries[2*i+1]=0'),
 ('if maximum<1 or maximum>16','if maximum<=1 or maximum>16'),
 ('if maximum<1 or maximum>16:','if maximum<1 or maximum>=16:'),
 ('if attached: return g3_model_refuse(2)','if attached: return g3_model_refuse(1)'),
 ('if animated: hooks=1','if animated: hooks=0'),
 ('if second: return gd_replace','if not second: return gd_replace'),
 ('part>=plan[16+index*3]','part>plan[16+index*3]'),
 ('let slot=plan[15+index*3]+part','let slot=plan[15+index*3]'),
 ('return gd_fnv1a(name)','return gd_fnv1a(b"")'),
 ('if not debug or bit>=64','if debug or bit>=64'),
 ('if binding<2 or binding>=8','if binding<=2 or binding>=8'),
 ('return attached and moving','return attached or moving'),
]
mutations += [
 ('if at>src.len: return g3_model_refuse(1)','if at>=src.len: return g3_model_refuse(1)'),
 ('if at==src.len: return g3_model_refuse(2)','if at==src.len: return g3_model_refuse(1)'),
 ('digest=src.read_u64_le(pos)','digest=src.read_u64_le(0)'),
 ('if count>src.len-pos: return g3_model_refuse(1)','if count>=src.len-pos: return g3_model_refuse(1)'),
 ('detail: pos+count, completed: digest','detail: pos+count, completed: 0'),
 ('if arena.len<128: return 10','if arena.len<128: return 9'),
 ('return gd_encode(edit w: arena, edit dst: buf, mode: 0','return gd_encode(edit w: arena, edit dst: buf, mode: 1'),
 ('as_u64(second_bytes)+12','as_u64(second_bytes)+13'),
 ('if code0!=0: return g3_model_refuse(code0)','if code0!=0: return g3_model_refuse(2)'),
 ('if code1!=0: return g3_model_refuse(code1)','if code1!=0: return g3_model_refuse(2)'),
 ('p: 0, v: pos-4','p: 0, v: pos'),
 ('detail: pos, completed: 2','detail: pos, completed: 1'),
 ('parts[i]!=0 and parts[i]<=limit','parts[i]!=0 and parts[i]<limit'),
 ('if parts[j]==parts[i]: return false','if parts[j]!=parts[i]: return false'),
 ('(info[1]!=0)!=colour or info[2]!=encoding','(info[1]!=0)!=colour and info[2]!=encoding'),
 ('detail: i, completed: q.offset','detail: i, completed: 0'),
]

mutations += [
 ('src.len-pos<12: return g3_model_refuse(1)','src.len-pos<12: return g3_model_refuse(2)'),
 ('src.len-pos<4: return g3_model_refuse(1)','src.len-pos<=4: return g3_model_refuse(1)'),
 ('return gd_encode(edit w: arena, edit dst: buf, mode: 0, web: false)','return gd_encode(edit w: arena, edit dst: buf, mode: 0, web: true)'),
]
