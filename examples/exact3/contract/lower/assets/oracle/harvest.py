import os, re, json, shutil
from pathlib import Path
def pieces(src,name,*spans):
    s=(src/(name+'.rs')).read_text()
    return '\n'.join(s[s.index(a):s.index(b,s.index(a)) if b else None] for a,b in spans)

def artifacts(tree,run,log):
    cmd=['cargo','build','--offline','--locked','--message-format=json','-p','contract-lower']
    crates=['contract_analyze','contract_types','contract_lower','exact_kernel_style','contract_syntax','exact_plan','exact_svg_file','sha2','exact_forma','serde_json','exact_num']
    libs={}
    libdirs=set()
    for entry in run(*cmd,cwd=tree,log=log).splitlines():
        if not entry.startswith('{'): continue
        row=json.loads(entry)
        if row['reason']=='compiler-artifact':
            name=row['target']['name']
            for file in row['filenames']:
                if file.endswith(('.rlib','.dylib','.so')):
                    libdirs.add(Path(file).parent)
                if file.endswith('.rlib'): libs[name]=Path(file)
        if row['reason']=='build-script-executed' and (Path(row['out_dir'])/'vocab.rs').exists():
            vocab=Path(row['out_dir'])/'vocab.rs'
        if row['reason']=='build-script-executed':
            candidate=Path(row['out_dir'])/'schema.rs'
            if candidate.exists() and 'pub fn symbol_role(' in candidate.read_text():
                schema=candidate
    deps=['-Ldependency='+str(p) for p in sorted(libdirs)]
    for c in crates: deps.extend(['--extern',f'{c}={libs[c]}'])
    return deps,vocab,schema

def runtime(tree,work,oracle,run,log):
    deps,_,_=artifacts(tree,run,log+'_build')
    d=work/'runtime'
    d.mkdir(exist_ok=True)
    (d/'assets').mkdir(exist_ok=True)
    fixture=json.loads((tree/'contract/lower/tests/fixtures/sounds.json').read_text())[0]
    (d/'assets/good.wav').write_bytes(bytes.fromhex(fixture['hex']))
    run('rustc','--edition=2024',oracle/'runtime.rs',*deps,'-Lnative=.', '-o',log,log=log+'_compile')
    out=run('./'+log,log=log)
    assert 'lower ' in out and 'icon limit.svg' in out and 'icon past.svg' in out and 'Ok([' in out and 'Err([' in out
    assert 'confined assets/a.svg false' in out and 'confined assets/gone.svg false' in out and 'confined app.json true' in out
    assert 'is 10.0 s' in out and 'is 11.0 s' in out
    assert 'invalid utf-8 sequence' in out and 'incomplete utf-8 byte sequence' in out
    return out

def harvest(lower,work,oracle,target,run,tree):
    deps,vocab,schema=artifacts(tree,run,'oracle_build')
    aliases=re.findall(r'^"([^"]+)" => Some\("',schema.read_text().split('pub fn symbol_role(')[1].split('_ => None')[0],re.M)
    assert aliases and len(set(aliases))==len(aliases)
    (work/'roles.txt').write_text('\n'.join(aliases))
    shutil.copy(oracle/'harvest.rs',work)
    for name in ['images','color_profile']:
        shutil.copy(lower/(name+'.rs'),work)
    (work/'vocab.rs').write_text(next(x for x in vocab.read_text().splitlines() if 'const IMAGE_HINTS:' in x))
    (work/'err.rs').write_text(pieces(lower,'error',('pub(crate) fn err<T>','/// The refusal')))
    (work/'sounds.rs').write_text(pieces(lower,'sounds',('use super::*;','#[cfg(test)]')))
    (work/'bundled.rs').write_text('use super::*;\n'+pieces(lower,'bundled',('const BUNDLED','/// Literal'),('fn svg_path','/// A literal'),('fn raster','/// The literal'),('fn refusal','#[cfg(test)]'))+'''
pub fn sniff(b:&[u8])->bool { raster(b) }
pub fn observe(s:&str){
    let error=refusal("image source",s,Span::default()).map(|e|e.message).unwrap_or_default();
    let offset=svg_path(s).map_or(u32::MAX,|p|u32::try_from(s.len()-p.len()).unwrap());
    println!("path\\t{}\\t{}\\t{}\\t{}\\t{}",hex(s.as_bytes()),is_outside(s),offset,hex(error.as_bytes()),exact_plan::is_portable_asset_path(s));
}''')
    (work/'fonts.rs').write_text((oracle/'fonts.rs').read_text()+pieces(lower,'fonts',('use super::*;','    /// The declared families'))+'}\n'+pieces(lower,'fonts',('fn join_pinned_weights',None)))
    shutil.copy(lower/'icon_svg.rs',work)
    (work/'icons').mkdir(exist_ok=True)
    shutil.copy(lower/'icons/confined.rs',work/'icons')
    (work/'icons.rs').write_text((oracle/'icons.rs').read_text()+pieces(lower,'icons',
        ('mod confined;', '/// The package an icon'), ('/// Where an icon', '    /// `icon`'),
        ("    /// The SVG's file",None)))
    (work/'symbols.rs').write_text('use exact_kernel_style::generated::SYMBOL_ROLES;\n'+pieces(lower,'symbols',
        ('pub(crate) fn role_by_apple_name','/// The role a literal')))
    rows=[]
    def add(tag,s):
        if isinstance(s,str): s=s.encode()
        rows.append(tag+'\t'+s.hex()+'\n')
    fixtures=json.loads((lower.parent/'tests/fixtures/sounds.json').read_text())
    for item in fixtures: add('wav',bytes.fromhex(item['hex']))
    for n in (2,3,4):
        for end in (2,3,4):
            add('wav',b'RIFF\0\0\0\0WAVELIST'+n.to_bytes(4,'little')+b'abcd'[:end])
    wav=bytearray.fromhex(fixtures[0]['hex'])
    for i in [0,4,8,11,12,19,20,35,36,43,44,45,46,49,50]: add('wav',wav[:i])
    for off,width,options in [(0,1,[0]),(8,1,[1]),(16,4,[15,0xffffffff]),(20,2,[0,3,7,65534]),(22,2,[0,2,3]),(24,4,[7999,8000,96000,96001,0xffffffff]),(32,2,[0,1,3]),(34,2,[8,24]),(40,4,[0,1,3,0xffffffff])]:
        for v in options:
            data=wav.copy()
            data[off:off+width]=v.to_bytes(width,'little')
            add('wav',data)
    for pad in [b'data0000',b'LIST\x01\0\0\0X!',b'LIST\xff\xff\xff\xff',wav[12:36]]:
        add('wav',wav[:12]+pad+wav[12:])
    for sub in [1,3,55]:
        add('wav',wav[:16]+b'(\0\0\0\xfe\xff'+wav[22:36]+bytes(8)+bytes([sub])+bytes(15)+wav[36:])
    for s in [b'',b'BM',b'B',b'II*\0',b'MM\0*',b'\0\0\1\0',b'GIF87a',b'GIF89a',b'\xff\xd8\xff',b'\x89PNG\r\n\x1a\n',b'RIFF1234WEBP',b'RIFF1234WEB']:
        add('raster',s)
    for t in 'avif avis heic heix hevc hevx mif1 msf1 jpeg'.split(): add('raster','1234ftyp'+t)
    for s in re.findall(r'^            (".*"),$',(lower/'bundled.rs').read_text(),re.M):
        add('path',json.loads(s))
    for s in ['assets/','Assets/a.svg','DECK/x.png','deck/.','././assets/Hi.SvG','deck/x.svg','deck//x.svg','assets/?x.svg','assets#x','assets/a.svg/','a+0-.:x.a','+a:x.a','a..b:x','foo:./xx','Assets','a\\b','foo/.','/icon.png','assets/a.svg','assets','./','..','./assets/./x','assets/../q.svg']:
        add('path',s)
    (work/'requests.tsv').write_text(''.join(rows))
    run('rustc','--edition=2024','harvest.rs',*deps,log='harvest_compile')
    raw=run('./harvest',stdin='requests.tsv',log='extra')
    original=(lower/'icon_svg.rs').read_text()
    body,tests=original.split('#[cfg(test)]',1)
    (work/'original.rs').write_text(body)
    (work/'svg.rs').write_text((oracle/'svg.rs').read_text()+tests)
    run('rustc','--edition=2024','--test','svg.rs',*deps,log='svg_compile')
    output=run('./svg','--nocapture','--test-threads=1',log='svg_harvest')
    rows=re.findall(r'svg\t[^\n]+',output)
    assert rows and any("<title>".encode().hex() in row for row in rows)
    body,tests=(lower/'icons/confined.rs').read_text().split('#[cfg(all(test, unix))]',1)
    (work/'reference.rs').write_text(body)
    (work/'confined.rs').write_text((oracle/'confined.rs').read_text()+tests)
    run('rustc','--edition=2024','--test','confined.rs',log='confined_compile')
    result=run('./confined','--nocapture',log='confined_harvest')
    files=re.findall(r'confined\t[^\n]+',result)
    assert files
    rows.extend(files)
    return raw+''.join(x+'\n' for x in rows)
