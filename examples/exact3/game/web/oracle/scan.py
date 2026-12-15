"""Audit the actual translation units, including generated tests."""
import collections,re

def scan(src):
    decl=re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)',src,re.M)
    duplicates=[n for n,count in collections.Counter(decl).items() if count>1]
    assert not duplicates, duplicates
    assert not re.search(r'\b(?:Slice\[i64\]|arena_new\(|Arena\[)',src)
    # This shell represents single-precision inputs by raw bits throughout.
    assert not re.search(r'\bf32\b',src)
    largest=0
    for block in re.split(r'^(?:pub )?fn ',src,flags=re.M):
        size=sum(int(bits)//8*int(n) for bits,n in re.findall(
            r'\bvar \w+:\s*FixedArray\[[iuf](\d+),\s*(\d+)\]',block))
        largest=max(largest,size)
    assert largest<=8192, largest
    dynamic=[line.strip()[:100] for line in src.splitlines()
             if '.eq_at(' in line and re.search(r'\.eq_at\([^,]+,(?!\s*b")',line)]
    assert not dynamic, dynamic
    return dict(declarations=len(decl),max_local_array_bytes=largest,duplicate_names=0,
                dynamic_needles=0,signed_slices=0,f32_expressions=0)
