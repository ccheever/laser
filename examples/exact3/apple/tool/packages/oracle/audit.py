"""Check test preservation and selected body replacements in the installed tree."""
import csv
import json
from hashlib import sha256
from pathlib import Path
import integration as i

def check():
    rows=list(csv.DictReader(Path('coverage.csv').read_text().splitlines()))
    assert len({row['rust_path'] for row in rows})==len(rows)==12
    hashes={}
    for row in rows:
        name=row['rust_path']
        data=(i.reference/name).read_bytes()
        assert len(data.splitlines())==int(row['rust_lines']),name
        assert all(Path(p).is_file() for p in row['k_paths'].split())
        installed=(i.tree/name).read_bytes()
        if row['kind']=='test':
            assert installed==data,name
        elif b'#[cfg(test)]' in data or b'#[cfg(all(test,' in data:
            begin=data.rindex(b"#[cfg(test)]") if name.endswith("native_views.rs") else data.index(b"#[cfg(")
            assert data[begin:] in installed,name
            data=data[begin:]
        else:
            continue
        hashes[name]=sha256(data).hexdigest()
    replaced={
        'calls.rs':(['fn record(', 'struct Operation', 'func completeModuleCommands(_ view: SessionView, _ accepted: Bool) {\n'],
                    ['at_packages_adapter','at_packages_registry','at_packages_pump']),
        'views.rs':(['writeln!'],['at_packages_views']),
        'routes.rs':(['serde_json::to_string','callbacks.contains('],['at_packages_route_source','at_packages_url_schemes']),
        'local.rs':(['result.purposes.extend(', 'result.callbacks.extend(', 'schema.streams.iter().any(', ' has no view for ', 'struct Provider {','seen.insert(module','self.providers','calls::Operation','let grants = access','let mut command = strings('],['at_packages_job','at_packages_requested','at_packages_providers','at_packages_compile','at_packages_attach','at_macos','at_packages_resolve']),
        'sdk.rs':(['fn unique(map: &mut BTreeMap','let mut dependencies =','packages: Inputs','--disable-automatic-resolution','target = bundle.join('],['at_packages_sdk_store','at_packages_sdk_build','at_packages_link','at_packages_swiftpm']),
        'frameworks.rs':(['part.parse()', 'struct Framework', 'dynamic.push(', 'fn stage(&self'],['at_sign_frameworks','at_packages_version','at_packages_image','at_packages_stage']),
        'reuse.rs':(['it.next_if(','fs::read(&dest)','-fdepscan=inline'],['at_host_object','at_packages_sdk_directory','at_packages_driver','at_packages_artifact','at_packages_tool_args','at_packages_reuse']),
        'bridge.rs':([],['at_discover_swift_sources','at_packages_entries','at_packages_visit','at_packages_order','at_packages_interfaces']),
    }
    for file,(absent,present) in replaced.items():
        body=(i.src/file).read_text().split('#[cfg(test)]\nmod tests',1)[0]
        assert all(x not in body for x in absent),file
        assert all(x in body for x in present),file
    ledger=(i.tool/'src/ledger.rs').read_text()
    assert 'at_ledger_live_symbols' in ledger and 'link map has no live symbols.' not in ledger
    assert 'fn walk_swift(' not in i.src.with_suffix('.rs').read_text()
    return dict(unchanged_tests=hashes,forwarded_symbols=['at_ledger_live_symbols']+[x for _,lst in replaced.values() for x in lst])

if __name__=='__main__':
    audit=check()
    Path('adapter-audit.json').write_text(json.dumps(audit,indent=2)+'\n')
    print('Preserved',len(audit['unchanged_tests']),'test sources or modules and checked',len(audit['forwarded_symbols']),'calls')
