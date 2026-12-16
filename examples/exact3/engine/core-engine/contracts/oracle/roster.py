"""Enumerate tests in the assigned paths and every case using the shared fixtures."""
import csv
from pathlib import Path
import re
import harness as h
import driver

SUPPORT=['support/coordinate.rs','support/scene.rs']


def cases(config):
    active={'feature = "development"',*driver.configs[config]}
    result={}
    with open('coverage.csv') as stream:
        for row in csv.DictReader(stream):
            path=Path(row['rust_path'])
            source=(h.rust/path).read_text()
            source=source.replace('#[test]\n#[cfg(feature = "development")]','#[cfg(feature = "development")]\n#[test]')
            names=re.findall(r'(?m)^(?:#\[cfg\(([^)]+)\)\]\n)?#\[test\]\nfn (\w+)\(',source)
            assert len(names)==source.count('#[test]'),path
            prefix=path.stem+'::' if path.parent.name=='contract' else ''
            for flag,name in names:
                if flag and flag not in active:
                    continue
                assert prefix+name not in result
                result[prefix+name]=str(path)
    return result


def support(config):
    path=h.rust/h.package/'src/failure_tests.rs'
    code=path.read_text()
    for fixture in SUPPORT:
        assert ('#[path = "../tests/'+fixture+'"]') in code
    names=re.findall(r'(?m)^#\[test\]\nfn (\w+)\(',code)
    assert len(names)==code.count('#[test]') and names
    if 'exact_native' not in driver.configs[config]:
        names=[name for name in names if '#[cfg(exact_native)]\n#[test]\nfn '+name+'(' not in code]
    return {'failure_tests::'+name:SUPPORT for name in names}
