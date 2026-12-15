"""Generate only boundary conversions, from the frozen K declarations."""
from pathlib import Path
import re
here=Path(__file__).resolve().parent
schema=(here.parents[2]/'shared.lsrk').read_text()
wanted={33,34,35,36,37,38,48,54,55,56,57,58,59,78,79,80,81,82,88,89,90,91}
read=[]
write=[]
for kind,name,num,body in re.findall(r'^(sum|record) Cs(\w+):  // type (\d+)\n((?:  .*\n)+)',schema,re.M):
    if int(num) not in wanted:continue
    variants=[]
    if kind=='record':
        variants.append(('Self',[f.strip().split(':')[0].removesuffix('_') for f in body.splitlines()]))
    else:
        for line in body.splitlines():
            tag,_,sig=line.strip().partition('  // ')
            variants.append(('Self::'+tag,[field.split()[0] for field in re.split(r', (?=[a-z]\w* )',sig)] if sig else []))
    scalar=not any(fields for _,fields in variants)
    reader=[]
    writer=[]
    for tag,(case,fields) in enumerate(variants):
        named=fields and fields[0]!='arg0'
        op,cl=('{','}') if named else ('(',')')
        pattern=case+(op+','.join(fields)+cl if fields else '')
        args=','.join((f+':' if named else '')+f'Read::read(d,a[{i}])' for i,f in enumerate(fields))
        reader.append(f'{tag}=>'+case+(op+args+cl if fields else ''))
        val=f'({tag}u32).emit(w);' if scalar else f'w.extend([3,{num},{tag},{len(fields)}]);'
        writer.append(pattern+'=>{'+val+''.join(f+'.emit(w);' for f in fields)+'}')
    head='let tag=id;' if scalar else f'let (tag,a)=d.row(id,{num});'
    read.append('impl Read for '+name+' {fn read(d:&Store,id:u64)->Self{let _=d;'+head+'match tag{'+',\n'.join(reader)+',_=>panic!("invalid '+name+' tag {tag}")}}}')
    write.append('impl Emit for '+name+' {fn emit(&self,w:&mut Vec<u8>){match self{'+',\n'.join(writer)+'}}}')
assert len(read)==len(wanted)
Path('decode.rs').write_text('\n'.join(read))
Path('encode.rs').write_text('\n'.join(write))
