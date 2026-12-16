"""Match each original Swift hook case to the Rust answers it actually observed."""
import gzip, json, re, hashlib
from pathlib import Path
from replay import literal

def instrument(src):
    names=[]
    def tag(m):
        names.append(m[1])
        return m[0]+'\n    super::SWIFT_CASE.with(|t|t.set("'+m[1]+'"));'
    src=re.sub(r'#\[test\]\s+fn (\w+)\(\) \{',tag,src)
    src=src.replace('let created = |resident| super::create_app_session("create", "measure", resident);','''let created = |resident| {
        let text=super::create_app_session("create","measure",resident);
        super::save(serde_json::json!(["session","create","measure",resident,text]));
        text
    };''')
    src=src.replace('let at = |needle: &str| {','''let at = |needle: &str| {
        super::save(serde_json::json!(["origin_source",source,needle,source.find(needle)]));''')
    src=src.replace('let select = || crate::build::fold_sdk_source(dir.path().to_str().unwrap());','''let select = || {
        let answer=crate::build::fold_sdk_source(dir.path().to_str().unwrap());
        let name=answer.as_ref().ok().map(|p|p.file_name().unwrap().to_str().unwrap());
        super::save(serde_json::json!(["sdk",std::fs::read(&path).ok(),name]));
        answer
    };''')
    src=src.replace('hooks.select_header_search(false, &mut sources);','''hooks.select_header_search(false, &mut sources);
        super::save(serde_json::json!(["inspector",plan.route_inspectors.len(),hooks.window_host,
             sources.iter().any(|p|p.ends_with("Inspector.swift")),hooks.owner.enabled && hooks.owner.owner_keyboard]));''')
    assert names
    return src,names

def collect(trace,names,record):
    matched={name:set() for name in names}
    standard=set()
    extra=set()
    windows=set()
    for line in trace.read_bytes().splitlines():
        name,raw=line.split(b'\t',1)
        if json.loads(raw)[0]=='job':
            windows.add(raw)
            continue
        if name: matched[name.decode()].add(hashlib.sha256(raw).hexdigest())
        if json.loads(raw)[0] in ('origin_source','sdk','inspector'): extra.add(raw)
        else: standard.add(raw)
    missing=[key for key,items in matched.items() if not items]
    assert not missing,missing
    files={'hooks':sorted(standard),'fixtures':sorted(extra),'jobs':sorted(windows)}
    for field,rows in files.items():
        raw=b'\n'.join(rows)+b'\n'
        path=Path('oracle/'+field+'.jsonl.gz')
        if record and field=='jobs': path.write_bytes(gzip.compress(raw,mtime=0))
        assert raw==gzip.decompress(path.read_bytes()),field
    index={k:sorted(v) for k,v in matched.items()}
    path=Path('oracle/case-index.json')
    assert index==json.loads(path.read_text())
    return dict(hooks=len(standard),fixtures=len(extra),original_cases=len(matched),jobs=len(windows))

def tests():
    cases=[Path('oracle/fixtures.lsrk').read_text()]
    rows=gzip.decompress(Path('oracle/fixtures.jsonl.gz').read_bytes()).splitlines()
    for i,line in enumerate(rows):
        tag,*args=json.loads(line)
        if tag=='origin_source':
            s,needle,at=args
            expr=f'base_find(s: {literal(s)}, needle: {literal(needle)}, start: 0)=={at}'
        elif tag=='sdk':
            src,name=args
            result={None:0,'FoldContinuous.swift':1,'FoldHinge.swift':2}[name]
            expr=f'at_swift_fixture_sdk(present: {str(src is not None).lower()}, s: {literal(src or [])})=={result}'
        else:
            assert tag=='inspector'
            count,host,selected,enabled=args
            expr=f'at_swift_fixture_inspector({count},{str(host).lower()})=={int(selected)+2*int(enabled)}'
        cases.append(f'@export_abi\npub fn test_at_fixture_{i}() -> bool:\n\tfacets fuel\n\treturn {expr}\n')
    return '\n'.join(cases)
