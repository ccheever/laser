"""Replay the lead's root manifest provider against the pinned Rust function."""
import json,os,re,subprocess
from pathlib import Path

def original():
    text=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    a=text.index("pub(super) fn root_manifest_input(")
    return text[a:text.index("\n}",a)+2]

def differential(w,tree):
    (w/'manifest_original.rs').write_text(original())
    tests=(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/catalogue_metadata_tests.rs').read_text()
    start=tests.index('fn root_manifest_input_excludes_only_workspace_member_lists()')
    (w/'manifest_fixture.rs').write_text(tests[start:tests.index("\n}",start)+2])
    (w/'manifest.rs').write_bytes(Path('oracle/adapter/manifest.rs').read_bytes())
    args=['cargo','build','--offline','--locked','--release','-p','toml','--message-format=json']
    build=subprocess.run(args,cwd=tree,check=True,stdout=subprocess.PIPE,text=True,
                         env=dict(os.environ,CARGO_TARGET_DIR=str(w/'manifest-opt'),CARGO_PROFILE_RELEASE_LTO='false'))
    artifacts=[Path(f) for obj in map(json.loads,build.stdout.splitlines())
               if obj['reason']=='compiler-artifact' for f in obj['filenames']]
    toml=next(f for f in artifacts if f.name.split('-')[0].split('.')[0]=='libtoml' and f.suffix=='.rlib')
    command=['rustc','--edition=2021','-O','-Cpanic=abort','oracle/manifest_compare.rs','--extern',f'toml={toml}',
             '-L',w,'-lstatic=catalogue','-o',w/'manifest_compare']
    for directory in sorted(set(p.parent for p in artifacts)):
        command.extend(['-L',directory])
    subprocess.run(command,check=True)
    n=int(subprocess.check_output([w/'manifest_compare']))
    assert n>=1_000_000
    return dict(dependency=' '.join(args),command='manifest_compare',generated=n,fixture='root_manifest_input_excludes_only_workspace_member_lists',fixed=8)

def replay(work):
    source=(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/catalogue_metadata_tests.rs').read_text()
    cases=set(re.findall(r'#\[test\]\n(?:#\[ignore[^\n]*\n)?fn (\w+)\(',source))
    ran=set()
    for log in ('group.log','sdk.log'):
        ran.update(re.findall(r'^test build::catalogue::inputs::metadata_tests::(\w+) \.\.\. ok$',(work/log).read_text(),re.M))
    assert cases==ran and ran,(cases-ran,ran-cases)
    return sorted(ran)
