import os,re
from pathlib import Path
tests=Path(os.environ['RUST_TREE'],'game/steer/tests')
cases=set()
for p in tests.rglob('*.rs'):
    cases.update(re.findall(r'Limits::new\(([0-9.]+|f32::\w+), ([0-9.]+|f32::\w+), (\d+)\)',p.read_text()))
Path(os.environ['S'],'limits.rs').write_text('['+','.join('('+','.join(row)+')' for row in sorted(cases))+']')
edges=(tests/'edges.rs').read_text()
Path(os.environ['S'],'filter_school.rs').write_text(edges[edges.index('struct Grid4;'):edges.index('fn check_school_keeps_filter')])
# Read original argument declarations, including nested fragments. Preserve
# the fixture's original writer, negative-control generator and verdict.
delivery=Path(os.environ['RUST_TREE'],'game',Path.cwd().name,'tests/delivery_refusals.rs').read_text()
def extract_item(t,i):
    at=t.index('{',i)+1
    d=1
    while d:
        d+=(t[at]=='{')-(t[at]=='}')
        at+=1
    return t[i:at]
items=[]
i=delivery.index('fn delivery_refusals_encode')
while (j:=delivery.find('Refusal {',i))>=0:
    item=extract_item(delivery,j)
    items.append(item)
    i=j+len(item)
helpers='\n'.join(extract_item(delivery,delivery.index('fn '+f+'(')) for f in ['encode','zero_argument_bytes','check_wire','check_receipt'])
setup='let arguments=[7,3,5].map(Argument::Unsigned).to_vec();' if Path.cwd().name=='collide' else 'let max_f64=f64::from(f32::MAX); let exact_speed=(max_f64*max_f64+max_f64*max_f64).sqrt();'
Path(os.environ['S'],'receipt_fixture.rs').write_text(helpers+'\nfn fixture()->Vec<Refusal>{'+setup+'vec!['+',\n'.join(items)+']}')

motion=(tests.parent/'src/motion.rs').read_text()
Path(os.environ['S'],'look.rs').write_text(extract_item(motion,motion.index('fn look_3d(')))
Path(os.environ['S'],'wrap.rs').write_text(extract_item(motion,motion.index('fn wrap_angle(')))

school=(tests.parent/'src/school.rs').read_text()
# Compile the original private helpers together, including both planar paths.
lib=(tests.parent/'src/lib.rs').read_text()
plane=extract_item(lib,lib.index('enum Plane {'))
methods='\n'.join(extract_item(motion,motion.index('fn '+f+'(')) for f in ['project','dir'])
coincidence=extract_item(school,school.index('fn coincident_dir('))
Path(os.environ['S'],'coincident.rs').write_text(
    '#[derive(Copy,Clone)] '+plane+'\nimpl Plane {\n'+methods+'\n}\n'+coincidence)

decl=(Path(os.environ['RUST_TREE'])/'game'/Path.cwd().name/'src/refusal.rs').read_text()
records=sorted(re.findall(r'^    (\w+)\((.*?)\) = "E0(\d+)":',decl,re.M))
Path(os.environ['S'],'diagnostics.rs').write_text(repr([(i,len(args.split(',')) if args else 0,int(code)) for i,(_,args,code) in enumerate(records)]))

# Evaluate the reference format strings with distinct argument sentinels.
# Display and Debug differ for a string, so this also checks the format mask.
formats=[]
for _,args,code,msg in re.findall(r'^    (\w+)\((.*?)\) = "E0(\d+)": "(.*)";$',decl,re.M):
    names=[a.split(':')[0].strip() for a in args.split(',') if a]
    fields=''.join(f'let {key}="{chr(65+i)}";' for i,key in enumerate(names))
    formats.append('{'+fields+' emit('+code+','+str(len(names))+',format!("'+msg+'")); }')
assert len(formats)==18
Path(os.environ['S'],'formats.rs').write_text('{\n'+'\n'.join(formats)+'\n}')
