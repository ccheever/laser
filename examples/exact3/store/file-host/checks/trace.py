"""List test cases with observed K calls after a single group integration."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import sys

g=Path(sys.argv[1])
work=Path(os.environ['CARGO_TARGET_DIR'])/'file_host_groups'/g/'fh'
log=(work/'exact-store-file-host.log').read_text()
tested={name:status for name,status in re.findall(r'^test (\S+) \.\.\. (ok|ignored|FAILED)',log,re.M)}
seen={line.split(' fh_',1)[0] for line in (work/'calls.txt').read_text().splitlines()}
if g.name=='identity':
    import directory_trace
    seen.update(directory_trace.witnesses())
if g.name=='handles':
    import runpy
    extra=runpy.run_path('handles/extended.py')['validate']()
    # These results are from a separate native run under observe and
    # an explicit invocation of the one ignored hourly case.
    for name in extra:
        assert tested.get(name) in (None,'ok','ignored')
        tested[name]='ok'
    seen.update(extra)
if g.name in ('native','identity'):
    import directory_sweeps
    directory_sweeps.verify(g.name)
# The held-request threshold test exercises debt directly. Its core
# omission control proves the call even though no Disk was constructed.
if g.name=='disk':
    core=json.loads(Path('core/evidence.json').read_text())
    local=json.loads((g/'evidence.json').read_text())
    assert not core.get('failure') and not local.get('failure')
    assert all(core[k]==local[k] for k in ('rust_pin','compiler_pin','compiler_sha256','host','rustc'))
    audit=core['rung3']['bypass']
    if audit['rejected']['fh_light']=='changed outcome':
        seen.add(audit['witnesses']['fh_light'])
        print('core witness',audit['witnesses']['fh_light'])
# The fixture reader opens an existing image without appending. Check
# that call in the volume integration and the four appends in log.
if g.name=='log':
    prefix='native::explore_tests::readers_tests::window_tests::'
    names={n for n in tested if n.startswith(prefix)}
    fixture=prefix+'in_a_recoverys_window_a_reader_in_another_process_reads_under_its_heads_root'
    assert fixture in names and len(names)==5 and all(tested[n]=='ok' for n in names)
    source=work.parents[1]/'volume'/'fh'
    inputs={}
    groups={}
    for owner,folder,cases,entry,answer in [
        ('log',work,names-{fixture},'fh_log_end','4096 8192 12288'),
        ('volume',source,{fixture},'fh_load_layout','28672 false 0'),
    ]:
        data=Path(owner,'evidence.json').read_bytes()
        evidence=json.loads(data)
        assert not evidence.get('failure')
        groups[owner]=hashlib.sha256(data).hexdigest()
        for key in ('omission_rejected','answer_rejected'):
            assert entry in evidence['rung2'][key]
        passed=set(re.findall(r'^test (\S+) \.\.\. ok$',(folder/'exact-store-file-host.log').read_text(),re.M))
        assert cases<=passed
        for line in (folder/'calls.txt').read_text().splitlines():
            name,sep,words=line.partition(' '+entry+' ')
            if sep and name in cases:
                assert name not in inputs and words==answer,line
                inputs[name]=entry+' '+words
    assert set(inputs)==names
    (g/'window.json').write_text(json.dumps(dict(groups=groups,inputs=inputs),indent=2,sort_keys=True)+'\n')
    seen.update(inputs)
# The previous layout fails before the native partition calls.
# The volume owns this check. Join the two traces only for the six
# direct R4 cases, and require their actual preflight result.
if g.name=='native':
    group=work.parents[1]/'volume'/'fh'
    here=json.loads((g/'evidence.json').read_text())
    path=Path('volume/evidence.json')
    volume=json.loads(path.read_text())
    assert not here.get('failure') and not volume.get('failure')
    assert all(here[k]==volume[k] for k in ('rust_pin','compiler_pin','compiler_sha256','host','rustc'))
    assert 'fh_load_layout' in volume['rung2']['omission_rejected']
    prefix='native::explore_tests::readers_tests::head_sync_tests::r4_tests::'
    names={n for n in tested if n.startswith(prefix) and '::' not in n[len(prefix):]}
    assert len(names)==6 and all(tested[n]=='ok' for n in names)
    passed=set(re.findall(r'^test (\S+) \.\.\. ok$',(group/'exact-store-file-host.log').read_text(),re.M))
    assert names<=passed
    calls={}
    for line in (group/'calls.txt').read_text().splitlines():
        name,sep,words=line.partition(' fh_load_layout ')
        if sep and name in names:
            assert name not in calls
            calls[name]=words
    assert set(calls)==names,calls
    old=prefix+'r4_three_slot_file_is_refused_without_a_write'
    assert calls[old]=='24576 false 65540',calls
    assert all(words=='28672 false 0' for name,words in calls.items() if name!=old),calls
    result=dict(entry='fh_load_layout',inputs=calls,
                volume_sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                native_sha256=hashlib.sha256((g/'evidence.json').read_bytes()).hexdigest())
    (g/'r4.json').write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
    print('R4 layout witnesses',len(calls),calls[old])
    seen.update(names)
for row in csv.DictReader((g/'coverage.csv').open()):
    # Four r4_tests files retain the src kind from the inventory,
    # but are nested under a cfg(test) module in native/mod.rs.
    nested='/head_sync_tests/r4_tests/' in row['rust_path']
    if row['kind']!='test' and not nested:
        continue
    file=Path(os.environ['RUST_TREE'])/row['rust_path']
    text=file.read_text()
    tests=re.findall(r'#\[test\]\s*(?:#\[[^\]]*\]\s*|//[^\n]*\n\s*)*(?:pub(?:\([^)]*\))? )?fn (\w+)',text)
    hits=0
    for short in tests:
        matches=[t for t in tested if t.split('::')[-1]==short]
        if len(matches)==1 and tested[matches[0]]=='ok' and matches[0] in seen:
            hits+=1
        else:
            print('  unmatched',file.name,short)
    # An include is part of this file. Direct declarations cannot
    # prove replay for a suite spliced into the same test binary.
    for rel in re.findall(r'include!\("([^"]+)"\)',text):
        included=(file.parent/rel).read_text()
        if '#[test]' in included or 'include!' in included:
            print('  included suite requires its own trace',rel)
            assert row['status']!='replayed',file
    marks=text.count('#[test]')
    print(row['rust_path'],hits,'with observed K calls of',marks,'literal #[test] declarations')
    if row['status']=='replayed':
        assert hits==marks==len(tests)>0,file
