"""Compile disjoint copies of the changed K call paths in one test run.

Each line pairs a one-site mutation with its original Rust vector (or a
private test). Reuse unchanged callees. Require every seeded test to fail.
"""
import re


def copies(body, vectors, seeds):
    units = {}
    for decl,name in re.findall(
        r'(?ms)^((?:(?:pub )?fn|const) (\w+).*?)(?=^(?:@|(?:pub )?fn |const |record |//)|\Z)',body+vectors):
        assert name not in units,name
        units[name]=decl
    blocks=[body]
    for i,line in enumerate(seeds):
        case,old,new=line.split('|')
        test='test_wv_'+case
        assert test in units,test
        names={}
        def visit(name):
            if name in names:
                return names[name]
            source=units[name]
            for ref in set(re.findall(r'\b(?:wv_\w+|WV_\w+)\b',source))-{name}:
                if ref in units:
                    visit(ref)
            if (name!=test and old in source) or any(re.search(r'\b'+n+r'\b',source) for n in names):
                if name!=test and old in source:
                    assert name!=test and source.count(old)==1,(line,name)
                    source=source.replace(old,new,1)
                names[name]=('test_seed_'+str(i) if name==test else f'm{i}_{name}')
                for original,clone in names.items():
                    source=re.sub(r'\b'+original+r'\b',clone,source)
                blocks.append(source)
        visit(test)
        assert test in names,line
    return '\n'.join(blocks)
