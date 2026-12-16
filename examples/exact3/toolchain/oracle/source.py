from pathlib import Path
import shutil

import csv
from collections import defaultdict

def groups(root):
    with (root/'GROUPS.tsv').open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def plan(root,selected=None):
    sources={}
    for row in groups(root):
        if selected is not None and row['group'] not in selected: continue
        directory=root/row['group']
        if not directory.is_dir(): continue
        order=directory/'join.order'
        if not order.is_file(): order=directory/'order'
        if not order.is_file():
            raise ValueError(f"{directory.name} has no order or join.order")
        stems=[t for line in order.read_text().splitlines() for t in line.partition('#')[0].split()]
        files=[]
        for stem in stems:
            file=directory/(stem if stem.endswith('.lsrk') else stem+'.lsrk')
            if not file.is_file() or directory.resolve() not in file.resolve().parents:
                raise ValueError('missing group source '+str(file))
            if file.name=='types.lsrk':
                if file.read_bytes()!=(root/'types.lsrk').read_bytes():
                    raise ValueError(f"{directory.name} has a different types.lsrk")
                continue
            if file in files:
                raise ValueError('duplicate group source '+str(file))
            files.append(file)
        sources[directory.name]=files
    return sources

def assemble(root, work, selected=None):
    imports, bodies = defaultdict(list), []
    shutil.copyfile(root/'types.lsrk',work/'types.lsrk')
    for f in (root/'vendor/base').glob('*.lsrk'):
        shutil.copyfile(f,work/f.name)
    shutil.copyfile(root/'vendor/trust/origin.lsrk',work/'trust_origin.lsrk')
    verifier=['crypto/sha512','trust/field','trust/ed25519']
    (work/'trust_verify.lsrk').write_text('\n'.join(
        (root/'vendor'/(name+'.lsrk')).read_text() for name in verifier))
    api = 'types json writer names schema unicode update android_sdk core release cohort toolchain'.split()
    policy = [(root/'vendor/api'/(f+'.lsrk')).read_text() for f in api]
    policy.append((root/'payload/policy.lsrk').read_text())
    (work/'policy.lsrk').write_text('\n'.join(policy))
    if selected is not None and 'archive' in selected:
        # The isolated manifest check shares the original target diagnostics.
        selected=set(selected)|{'payload'}
    graph=plan(root,selected)
    if 'payload' in graph:
        shutil.copyfile(root/'shared/entries/xtc_entries.lsrk',work/'xtc_entries.lsrk')
    if 'client' in graph:
        shutil.copyfile(root/'shared/app/xtc_app.lsrk',work/'xtc_app.lsrk')
    if 'storage' in graph:
        shutil.copyfile(root/'shared/places/xtc_places.lsrk',work/'xtc_places.lsrk')
    if 'transport' in graph:
        shutil.copyfile(root/'shared/archive/xtc_archive.lsrk',work/'xtc_archive.lsrk')
        shutil.copyfile(root/'shared/origin/xtc_origin.lsrk',work/'xtc_origin.lsrk')
        shutil.copyfile(root/'shared/deadline/xtc_deadline.lsrk',work/'xtc_deadline.lsrk')
        shutil.copyfile(root/'shared/commit/xtc_commit.lsrk',work/'xtc_commit.lsrk')
    if 'catalog' in graph:
        shutil.copyfile(root/'shared/verified/xtc_verified.lsrk',work/'xtc_verified.lsrk')
        shutil.copyfile(root/'shared/signatures/xtc_signatures.lsrk',work/'xtc_signatures.lsrk')
    if 'origin' in graph:
        shutil.copyfile(root/'shared/authenticated/xtc_authenticated.lsrk',work/'xtc_authenticated.lsrk')
        shutil.copyfile(root/'shared/chain/xtc_chain.lsrk',work/'xtc_chain.lsrk')
        shutil.copyfile(root/'shared/floor/xtc_floor.lsrk',work/'xtc_floor.lsrk')
        shutil.copyfile(root/'shared/sync/xtc_sync.lsrk',work/'xtc_sync.lsrk')
        shutil.copyfile(root/'shared/prepared/xtc_prepared.lsrk',work/'xtc_prepared.lsrk')
    if 'publish' in graph:
        shutil.copyfile(root/'shared/trustledger/xtc_trustledger.lsrk',work/'xtc_trustledger.lsrk')
        shutil.copyfile(root/'shared/durable/xtc_durable.lsrk',work/'xtc_durable.lsrk')
        shutil.copyfile(root/'shared/headlog/xtc_headlog.lsrk',work/'xtc_headlog.lsrk')
        shutil.copyfile(root/'shared/held/xtc_held.lsrk',work/'xtc_held.lsrk')
        shutil.copyfile(root/'shared/staged/xtc_staged.lsrk',work/'xtc_staged.lsrk')
        shutil.copyfile(root/'shared/backup/xtc_backup.lsrk',work/'xtc_backup.lsrk')
        shutil.copyfile(root/'shared/signer/xtc_signer.lsrk',work/'xtc_signer.lsrk')
        shutil.copyfile(root/'shared/reader/xtc_reader.lsrk',work/'xtc_reader.lsrk')
        shutil.copyfile(root/'shared/pages/xtc_pages.lsrk',work/'xtc_pages.lsrk')
        shutil.copyfile(root/'shared/lease.lsrk',work/'lease.lsrk')
        shutil.copyfile(root/'shared/checkpoint/xtc_checkpoint.lsrk',work/'xtc_checkpoint.lsrk')
        shutil.copyfile(root/'shared/paths/paths.lsrk',work/'paths.lsrk')
    if 'archive' in graph:
        shutil.copyfile(root/'shared/parts/xtc_parts.lsrk',work/'xtc_parts.lsrk')
        # The public zlib entry expects an exact length. The gzip reader
        # joins the unchanged private DEFLATE reader to count each member.
        graph['archive'][:0]=[root/'vendor/asset-bake'/(n+'.lsrk')
                              for n in ['types','message','inflate','deflate']]
        grants=['sha256','text','paths','codec']
        (work/'gr_windows.lsrk').write_text('from "text.lsrk" import base_compare, base_validate\n'+'\n'.join(
            (root/'vendor/grants'/(name+'.lsrk')).read_text() for name in grants))
    if 'catalog' in graph and 'client' not in graph and 'transport' not in graph:
        graph['catalog'].insert(0,root/'transport/wire.lsrk')
    if 'client' in graph and 'transport' not in graph:
        # Use exactly the same hex decoder for trust-state hashes.
        graph['client'].insert(0,root/'transport/wire.lsrk')
    if 'transport' in graph and 'archive' not in graph:
        # The isolated transport check uses the same membership table
        # as the joined library without adding the full installer.
        graph['transport'].insert(0,root/'archive/parts.lsrk')
    for group,files in graph.items():
        for f in files:
            if group=='catalog' and f.name=='history.lsrk':
                shutil.copyfile(f,work/'catalog_history.lsrk')
                continue
            if group=='signing' and f.name=='role_support.lsrk':
                role=['base/digest','trust/lib','trust/origin','crypto/sha256','trust/parse','trust/serialize','trust/threshold']
                (work/'trust_role.lsrk').write_text(f.read_text()+'\n'+'\n'.join(
                    (root/'vendor'/(name+'.lsrk')).read_text() for name in role))
                continue
            for line in f.read_text().splitlines():
                if line.startswith('from "'):
                    name=line.split('"')[1]
                    if name not in ('xtc_entries.lsrk','policy.lsrk','types.lsrk','lease.lsrk','paths.lsrk','xtc_pages.lsrk','xtc_reader.lsrk','xtc_signer.lsrk','xtc_durable.lsrk','xtc_headlog.lsrk','xtc_held.lsrk','xtc_staged.lsrk','xtc_backup.lsrk','xtc_trustledger.lsrk','xtc_authenticated.lsrk','xtc_app.lsrk','xtc_places.lsrk','xtc_checkpoint.lsrk','xtc_prepared.lsrk','xtc_commit.lsrk','xtc_sync.lsrk','xtc_deadline.lsrk','xtc_origin.lsrk','xtc_archive.lsrk','xtc_floor.lsrk','xtc_chain.lsrk','xtc_signatures.lsrk','xtc_verified.lsrk','xtc_parts.lsrk','trust_origin.lsrk','trust_verify.lsrk','trust_role.lsrk','gr_windows.lsrk','catalog_history.lsrk') and not (root/'vendor/base'/name).is_file():
                        raise ValueError(f"{group} must stage the dependency {name} in its join.order")
                    for symbol in line.split(' import ')[1].split(','):
                        if symbol.strip() not in imports[name]:imports[name].append(symbol.strip())
                else:
                    bodies.append(line)
            bodies.append('')
    if 'trust_role.lsrk' in imports:
        # Its private trust functions need the original digest and origin
        # sources. Resolve all public consumers to the same native exports.
        for name in ('digest.lsrk','trust_origin.lsrk'):
            for symbol in imports.pop(name,[]):
                if symbol not in imports['trust_role.lsrk']:imports['trust_role.lsrk'].append(symbol)
    prefix=[f'from "{name}" import '+', '.join(syms) for name,syms in imports.items()]
    src = '\n'.join(prefix + bodies)
    (work/'xtc.lsrk').write_text(src)
    return src

def fixtures(tree, work):
    tests = (tree/'toolchain/src/payload_tests.rs').read_text()
    start = tests.index('fn build_elf64(')
    end = tests.index('#[test]', start)
    pe = tests[tests.index("    let mut pe ="):tests.index("    for (component, entry)")]
    (work/'fixtures.rs').write_text(tests[start:end]+'fn images() -> ([u8; 1024],[u8; 1024]) {\n'+pe+'    (pe,dll)\n}\n')

    # Oracle-only extraction. Never link this fixture into the overlay.
    payload=(tree/'toolchain/src/payload.rs').read_text()
    lib=(tree/'toolchain/src/lib.rs').read_text()
    def body(text, name):
        i=text.index('fn '+name+'(')
        return text[i:text.index('\n}',i)+2]+'\n'
    dll=''.join(body(payload,n) for n in ('bad','u16_le','u32_le','verify_windows_image'))
    (work/'dll_reference.rs').write_text(dll)
    (work/'mode_reference.rs').write_text(body(lib,'archive_executable'))
    files=payload[payload.index('const METADATA_EXTENSIONS:'):payload.index('fn bad(')]
    files+=''.join(body(payload,n) for n in ('has_native_magic','is_metadata_path','is_android_so_path','is_dev_host_metadata_path','has_code_signature_component','managed_command'))
    start=payload.index('        match component {',payload.index('fn verify_walk('))
    end=payload.index('\n    }\n    Ok(())',start)
    files+="""
fn choose(component: Component,rel:&str,target:&str,strict_host:bool,meta:&fs::Metadata,bytes:&[u8])->Choice{
    let path=Path::new(rel);
    let verified_mobile=&mut 0;
"""+payload[start:end]+'\n    Ok(())\n}\n'
    (work/'file_reference.rs').write_text(files)
