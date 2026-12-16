"""Audit the actual translation units, including generated tests."""
import collections,re

def scan(src):
    decl=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',src,re.M)
    duplicates=[n for n,count in collections.Counter(decl).items() if count>1]
    assert not duplicates, duplicates
    assert not re.search(r'\b(?:Slice\[i64\]|arena_new\(|Arena\[)',src)
    # This shell represents single-precision inputs by raw bits throughout.
    assert not re.search(r'\bf32\b',src)
    # Include nested numeric row arrays with C field and trailing padding.
    layout={k+str(n):(n//8,n//8) for n in (8,16,32,64) for k in 'iuf'}
    for name,fields in re.findall(r'^pub record (Web\w+):\n((?:\t\w+: \w+\n)+)',src,re.M):
        end,align=0,1
        for field in fields.splitlines():
            size,a=layout[field.split()[-1]]
            end=(end+a-1)//a*a+size
            align=max(align,a)
        layout[name]=((end+align-1)//align*align,align)
    largest=0
    for block in re.split(r'^(?:pub )?fn ',src,flags=re.M):
        size=sum(layout[t][0]*int(n) for t,n in re.findall(
            r'\bvar \w+:\s*FixedArray\[(\w+),\s*(\d+)\]',block))
        largest=max(largest,size)
    assert largest<=8192, largest
    dynamic=[line.strip()[:100] for line in src.splitlines()
             if '.eq_at(' in line and re.search(r'\.eq_at\([^,]+,(?!\s*b")',line)]
    assert not dynamic, dynamic
    return dict(declarations=len(decl),max_local_array_bytes=largest,duplicate_names=0,
                dynamic_needles=0,signed_slices=0,f32_expressions=0)
