"""Isolate each change in its own copy of the affected K functions.
Call one existing differential case unchanged except for symbol routing."""
import re

# Function(s) to clone from leaf to caller, changed expression, replacement,
# zero-based vector in the replay list.
command='gc_authoring_description_check_command_value'
extents='gc_authoring_description_check_command_extents'
numeric='gc_authoring_description_numeric_kind'
within='gc_content_within'
case='gc_content_case'
faults=[
    (['gc_content_hash'],'gd_hash_bytes','gd_hash_raw',273),
    ([command,case],'r.code=2','r.code=0',0),
    ([command,case],'r.code=3','r.code=0',46),
    ([command,case],'r.code=4','r.code=0',38),
    ([command,case],'r.code=5','r.code=0',37),
    ([command,case],'r.code=7','r.code=0',2),
    ([command,case],'r.code=6','r.code=0',47),
    ([command,case],'if limit==0: return r','if limit==0: limit=1',57),
    ([command,case],'if tag==3 or tag==5: limit=b','if tag==3: limit=b',75),
    ([command,case],'if tag==4: limit=as_u32(data[0])','if tag==4: limit=0',75),
    ([command,case],'if tag==2: limit=data.read_u32_le(0)','if tag==2: limit=0',75),
    ([within,command,case],'raw<=gc_content_unsigned(hi)','raw<gc_content_unsigned(hi)',97),
    ([within,command,case],'v<lower or v>upper','v<=lower or v>upper',112),
    ([within,command,case],'x<=hi','x<hi',222),
    ([numeric,case],'child<=10','child<10',239),
    ([extents,case],'lo>hi','lo==hi',261),
    ([extents,case],'if bad.code!=0:', 'if bad.code==0:',264),
]
def mutants(src, tests):
    copies=[]
    for i,(chain,old,new,index) in enumerate(faults):
        names={name:f'{name}_seed_{i}' for name in chain}
        def reroute(line):
            return re.sub(r'\b\w+(?=\()',lambda m:names.get(m[0],m[0]),line)
        for j,name in enumerate(chain):
            match=re.search(r'^(?:pub )?fn '+name+r'\(.*\n(?:\t.*\n|\n)*',src,re.M)
            assert match,name
            fn=match[0]
            if j==0:
                assert fn.count(old)==1, (name,old)
                fn=fn.replace(old,new)
            copies.append(reroute(fn))
        trial=reroute(tests[index])
        assert trial!=tests[index], (chain,index)
        copies.append(re.sub(r'test_gc_\w+',f'test_gc_content_seed_{i}',trial))
    return src+''.join(copies)
