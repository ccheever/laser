"""Specific semantic faults in addition to the sampler. A failed build never counts."""
from pathlib import Path
import tempfile,subprocess,sys,shutil

faults=[
    ('aspect ratio M7','id>5 and id!=30','id>5 and id!=31'),
    ('field depth M9','prev.size>=64','prev.size>=63'),
    ('jpeg SOF M1','if n<7: return 0','if n<6: return 0'),
    ('installed refusal','b"the installed asset changed"','b"the installed asset changed!"'),
    ('link length','job[5]=old[4]','job[5]=old[3]'),
    ('key order','return x.slot<y.slot','return x.slot>y.slot'),
    ('key lookup','if order==0: return as_i64(mid)+1','if order==0: return as_i64(mid)'),
    ('cache permutation','table[i*3+2]=item.slot+1','table[i*3+2]=item.slot'),
    ('duplicate key','key.len=0','key.len=1'),
    ('path containment','base_compare(a: path.take(app.len), b: app)!=0','false'),
    ('digest equality','base_compare(a: digest, b: before)==0','true'),
    ('commit shape','job.len!=12 or totals.len!=2','job.len!=12 and totals.len!=2'),
    ('facts capacity','if facts.len<2 or dst.len<64: return -1\n\tif web_assets_digest','if facts.len<=2 or dst.len<64: return -1\n\tif web_assets_digest'),
    ('digest capacity','if facts.len<2 or dst.len<64: return -1\n\tif web_assets_digest','if facts.len<2 or dst.len<=64: return -1\n\tif web_assets_digest'),
    ('digest omitted','web_assets_digest(data:, edit dst: dst.take_mut(64))!=64','false'),
    ('png','b"IHDR"','b"IDHR"'),
    ('jpeg','m!=204','m!=205'),
    ('gif','read_u16_le(6)','read_u16_le(7)'),
    ('webp','bits>>14','bits>>15'),
    ('svg','lower: b"svg"','lower: b"svx"'),
    ('pixel rounding','rounded<1.0','rounded<2.0'),
    ('image binding','tag.len!=3','tag.len!=4'),
    ('style axes','axes&42','axes&0'),
    ('html','b" width=','b" heights='),
    ('js','b"width:\'','b"height:\''),
    ('video detection','tags[i]==12','tags[i]==13'),
    ('runtime','not text.eq_at(0,b"//")','text.eq_at(0,b"//")'),
    ('pagehide','b"mediaDestroyAll();"','b"mediaDestroy();"'),
    ('after patch','b"if(parent===r)"','b"if(parent!==r)"'),
    ('mount','b"if(row.media)mediaSync','b"if(row.media)mediaSkip'),
    ('retire','b"mediaUnmount(node);"','b"mediaMount(node);"'),
    ('media property','b"muted:"','b"mute:"'),
    ('media selector','rows[i*3]!=0','rows[i*3]==0'),
    ('literal','if id!=42: return -3','if id==42: return -3'),
    ('script protection','if c==60:','if c==61:'),
    ('dynamic row','b"$media("','b"$video("'),
    ('source suffix','s[i]==63 or s[i]==35','s[i]==63 and s[i]==35'),
    ('sha256 hex','b"0123456789abcdef"','b"0123456789abcdeg"'),
    ('published path','if n>12: n=12','if n>12: n=11'),
    ('local url','if web_images_local(source):','if not web_images_local(source):'),
    ('cache key','not emit or emitted','not emit and emitted'),
    ('diagnostic','b"Cannot read local asset ','b"Cannot write local asset '),
    ('projection','if state!=2: continue','if state!=1: continue'),
    ('installed metadata','installed[6]=as_u64(path)','installed[6]=0'),
    ('frame','b"exact-static-asset','b"exact-static-image'),
    ('flow','if op==28:','if op==29:'),
    ('scoped traversal','if a.kind==7 and not web_images_derive','if a.kind==8 and not web_images_derive'),
]

def seeds(work,stage):
    cmd=[sys.executable,'-B',str(Path('oracle/mutant.py').resolve())]
    files=Path('order').read_text().split()
    refused=stage['refused']=[]
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        root=Path(tmp)
        for f in files+['order','oracle/state.lsrk']:
            shutil.copyfile(f,root/Path(f).name)
        for name,a,b in [('baseline',None,None)]+faults:
            if a:
                [path]=[Path(f) for f in files if a in Path(f).read_text()]
                assert path.read_text().count(a)==1,name
                (root/path.name).write_text(path.read_text().replace(a,b))
            p=subprocess.run(cmd,cwd=root,capture_output=True,text=True)
            if p.returncode!=(41 if a else 0):
                raise RuntimeError(f'{name} returned {p.returncode}\n{p.stdout[-800:]}\n{p.stderr[-800:]}')
            if a:
                shutil.copyfile(path,root/path.name)
                refused.append(name)
            print(name,p.returncode,flush=True)
if __name__=='__main__':
    import os
    seeds(Path(os.environ['TMPDIR']),{})
