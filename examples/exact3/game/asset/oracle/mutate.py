"""Run each mutant alone with its targeted replay and unmodified dependencies."""
from pathlib import Path
import os, re, subprocess
d=Path(os.environ['S'])
src=(d/'suite.lsrk').read_text()
mutations=[
('R01','bundles','if ga_contains(mask:, enc: tag): return 831','if false: return 831'),
('R03','bundles','if b[p+28]==6 and as_u32(b[p+33])!=enc: return 824','if false: return 824'),
('R04','models','if srgb!=(j==0 or j==3): return 836','if srgb!=(j==0): return 836'),
('R05','models',' or as_u32(cat[first+33])!=info[2]: return 836',': return 836'),
('R06','models','if cat[56+prev*64]==5 or prev<idx: break','if cat[56+prev*64]==5: break'),
('R07','probe','if mask>7 or (mask&held)!=held:','if (mask&held)!=held:'),
('R13','owner','if start>end or end>state[1]: return 827','if end>state[1]: return 827'),
('R15','bundles','if nr>(b.len-p)/12: return 820','if nr>(b.len-p)/13: return 820'),
('P01','probe','if rows[(base+half)*6]<=id: base=base+half','if rows[(base+half)*6]<id: base=base+half'),
('P02','probe','		if row[0]<=id: range[0]=range[2]','		if row[0]<id: range[0]=range[2]'),
('RF1','wide','as_u64(height)>0x3fffffffffffffff','as_u64(height)>=0x3fffffffffffffff'),
('RF1_row','wide','if ga_pixel_overflow(width: info[0], height: rows): return 841','if ga_pixel_overflow(width: info[0], height: rows): return 827'),
('N03','manual','border*2>as_u64(w)','border*2>=as_u64(w)'),
('N04','wire_160','a>256','a>257'),
('N05','wire_160','n>65535','n>65536'),
('N07','model_384',' or occ<zero_float',''),
('N09','motion_30',' or (interp<2 and j>=4)',''),
('M02','wire','>GA_PICTURE_BYTES/4','>=GA_PICTURE_BYTES/4'),
('M06','wire','keep>8','keep>9'),
('M08','manual',' or y>4294967295',''),
('M09','motion_25',' or delta< -epsilon',''),
('M11','variants','b[p-4]>=b[p+20]','b[p-4]>b[p+20]'),
('M12','model',' or (address&3)==3',''),
('M13','faultsound_2','n%channels!=0 and seed!=5','n%channels!=0 and seed!=5 and seed!=4'),
('model','model','if vertices==0','if vertices==3'),
('motion','motion_10','joints>256 or clips>65535','joints>257 or clips>65535'),
('ranges','motion_1','pairs[i*2+1]=spans[i+1]','pairs[i*2+1]=0'),
('reopen','owner','if state[0]!=GA_NONE or slot==GA_NONE','if slot==GA_NONE'),
('owner','owner','state[0]=GA_NONE','state[0]=0'),
('wire','wire','if b[4]!=kind: return 822','if b[4]!=kind: return 821'),
('lookup','lookup','cost[0]+=1','cost[0]+=2'),
('pcm','pcm','dd=dd+%','dd=dd-%'),
('pixel','pixel','v=v+%dst','v=v-%dst'),
('chain','chain','if enc==2: return 8','if enc==2: return 4'),
('levels','levels','span[1]=as_u32(p)','span[1]=as_u32(p)+1'),
('tag','encoding','if tag>3: return GA_NONE','if tag>4: return GA_NONE'),
('mip_length','bad_mips','if b.len<16: return 820','if b.len<16: return 827'),
('mask','mask','return mask&15','return mask&7'),
('variants','variants','masks[i]&supported&15','masks[i]&15'),
('fact_order','facts','rows[order[i]*6+j]','rows[order[i]*6]'),
('cursor','cursor','if n>src.len-4','if n>=src.len-4'),
('facts','facts','rows[p-6]>=id','rows[p-6]>id'),
('decl','decl','row[3]=as_u64(code)','row[3]=0'),
('rectangle','rectangle','return key|GA_NAMED','return key'),
('schema','schema','n: 6, at: p','n: 5, at: p'),
('install','registration','if state[1]!=ack: return 824','if state[1]!=ack: return 0'),
('kind','decl','ty.len==5 and ty.eq_at(0,b"Model")','ty.len==4 and ty.eq_at(0,b"Model")'),
('registration','registration','resource[2]=1','resource[2]=0'),
('errors','errors','if code==837: return ga_copy','if code==840: return ga_copy'),
('prior','row','as_u64(above.len)!=stride','as_u64(above.len)<stride'),
('store','bundle','desc[1]=p','desc[1]=0'),
('metrics','bundle','m[3]+=size','m[3]+=size+1'),
('bundle','bundle','if b.len<8: return 820','if b.len<8: return 821'),
('target','delivery_0','GaSurface.Array: return 1','GaSurface.Array: return 2'),
('credit','delivery_2','let cost=as_u64(pitch)*as_u64(owners)','let cost=as_u64(pitch)*(as_u64(owners)+1)'),
('admission','delivery_1','return 835','return 836'),
('publication','delivery_1','shelf[0]=1','shelf[0]=0'),
('transfer_policy','transfer','if animated or s[0]==0','if s[0]==0'),
('cancel','transfer','release[n]=i','release[n]=i+1'),
('animated','transfer','if animated: code=ga_animation','if not animated: code=ga_animation'),
('writer','writer','v: names.len)','v: names.len+1)'),
('compose','compose','dst[i*4+3]=pose[i]','dst[i*4+3]=GA_ZERO'),
('example','verdicts','hash=gd_fnv1a(b"")','hash=gd_fnv1a(b"x")'),
('motion_counts','motion_counts','==827: total+=1','==826: total+=1'),
('seeded','seeded','if seed!=4: return 827','if seed!=44: return 827'),
('geometry','geometry','if j==5: p=ga_put(edit b: dst, p:, v: 0)','if j==5: p=ga_put(edit b: dst, p:, v: 1)'),
('paint','paint','dst[7]=1','dst[7]=0'),
('header','levels','dst[5]=2','dst[5]=1'),
]
# Keep exactly the transitive functions of each test. All signatures occupy
# one line, and the newline after a function body is followed by a dedent.
fn=re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?fn (\w+)\(.*(?:\n\t.*)*')
funcs={m[1]:m[0] for m in fn.finditer(src)}
types=fn.sub('',src)
def subset(group):
    pattern=r'test_ga_'+group+(r'_\d+' if not group[-1].isdigit() else '')
    todo=[n for n in funcs if re.fullmatch(pattern,n)]
    assert todo,group
    seen=set()
    while todo:
        key=todo.pop()
        if key in seen:continue
        seen.add(key)
        todo.extend(n for n in re.findall(r'\b(\w+)\(',funcs[key]) if n in funcs)
    return types+'\n'+'\n'.join(v for k,v in funcs.items() if k in seen)+'\n'

for name,group,old,new in mutations:
    unit=subset(group)
    assert old in unit,(name,old)
    path=d/('mutant_'+name+'.lsrk')
    path.write_text(unit.replace(old,new,1))
    p=subprocess.run([os.environ['LASER'],'test',str(path),'--target=native64'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (d/('mutant_'+name+'.log')).write_text(p.stdout)
    if p.returncode==0 or not re.search(r'FAIL (test_ga_\w+): pilot=Ok\(0\) arm1=`\1 0 0` arm2=`\1 0 0`',p.stdout):
        raise RuntimeError((name,p.stdout[:800]))
    print('refused',name,flush=True)
