from pathlib import Path
import re,shutil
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
    shutil.copy(base/'assets.rs',work)
    shutil.copy(base/'observe.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',*flags,'observe.rs','-o','observe')
    run('./observe')
    for name in ['look','pools','catalogues','setup']:
        data=(work/(name+'.bin')).read_bytes()
        path=base/(name+'.hex')
        if update: path.write_text(''.join(data[i:i+64].hex()+'\n' for i in range(0,len(data),64)))
        assert data==bytes.fromhex(path.read_text()),'models drift in '+name

def cases(info,literal):
    code=''
    info['vectors']={}
    for name,count,stride in [('look',320,256),('pools',72,48),('catalogues',90,0),('setup',1,8)]:
        data=bytes.fromhex((base/(name+'.hex')).read_text())
        if stride: assert len(data)==count*stride
        code+=literal('G3_MODEL_'+name.upper(),data)
        info['vectors'][name]=count
    return code+'\n'+(base/'models.lsrk').read_text()+'\n'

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
 ('if code!=0: return g3_model_refuse(code)','if code!=0: return g3_model_refuse(837)'),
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
