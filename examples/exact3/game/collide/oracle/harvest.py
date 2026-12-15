import os, re
from pathlib import Path
parts = Path(os.environ['RUST_TREE'],'game/collide/tests/collide/parts.rs').read_text()
Path(os.environ['S'],'cells.rs').write_text(re.search(r'const CELLS:.*?\n\];',parts,re.S)[0])
wide=Path(os.environ['RUST_TREE'],'game/collide/src/wide.rs').read_text()
Path(os.environ['S'],'round.rs').write_text(wide[wide.index('pub fn below'):wide.index('/// Clamps')])
contacts=Path(os.environ['RUST_TREE'],'game/collide/tests/collide/contacts.rs').read_text()
given=contacts.split('let given = vec![')[1].split('];')[0]
Path(os.environ['S'],'contacts.rs').write_text('vec!['+given+']')
fallback=Path(os.environ['RUST_TREE'],'game/collide/tests/fallback_contract.rs').read_text()
Path(os.environ['S'],'rotations.rs').write_text(fallback[fallback.index('const PAST:'):fallback.index('const ZERO:')])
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

decl=(Path(os.environ['RUST_TREE'])/'game'/Path.cwd().name/'src/refusal.rs').read_text()
records=sorted(re.findall(r'^    (\w+)\((.*?)\) = "E0(\d+)":',decl,re.M))
Path(os.environ['S'],'diagnostics.rs').write_text(repr([(i,len(args.split(',')) if args else 0,int(code)) for i,(_,args,code) in enumerate(records)]))
Path(os.environ['S'],'wide_cases.rs').write_text(wide[wide.index('use exact_game_core'):wide.index('/// A list of at most')])
pair=(Path(os.environ['RUST_TREE'])/'game/collide/src/pair.rs').read_text()
Path(os.environ['S'],'seeds.rs').write_text(extract_item(pair,pair.index('fn seeds(')))
# Link the private reference geometry directly from the pinned source tree.
root=Path(os.environ['RUST_TREE'],'game/collide/src').resolve()
Path(os.environ['S'],'geometry.rs').write_text(
    ''.join(f'#[path=r"{root}/{module}.rs"] mod {module};\n' for module in ('wide','near')))

# Evaluate the reference format strings with distinct argument sentinels.
# Display and Debug differ for a string, so this also checks the format mask.
formats=[]
for _,args,code,msg in re.findall(r'^    (\w+)\((.*?)\) = "E0(\d+)": "(.*)";$',decl,re.M):
    names=[a.split(':')[0].strip() for a in args.split(',') if a]
    fields=''.join(f'let {key}="{chr(65+i)}";' for i,key in enumerate(names))
    formats.append('{'+fields+' emit('+code+','+str(len(names))+',format!("'+msg+'")); }')
assert len(formats)==18
Path(os.environ['S'],'formats.rs').write_text('{\n'+'\n'.join(formats)+'\n}')
