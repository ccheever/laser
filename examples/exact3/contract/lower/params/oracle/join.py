from pathlib import Path
import os, runpy, sys

root = Path(__file__).resolve().parents[1]
parts = (root/'sources.txt').read_text().splitlines()
vendored = (root/'vendor.txt').read_text().splitlines()
services = ['design','occurrences','expansion','classes','syntax_index','facts','source_map','cli_params','param_folded','file_tokens','element_attrs','param_visit','timing_sites','scale_batch','param_ranges']
contracts=['syntax/shared/document']+['types/shared/'+x for x in ['lexical','inferred','checked','checked_shapes','ternaries']]
def body(standalone=False):
    files = vendored+parts if standalone else parts
    lead = runpy.run_path(str(root.parent/'oracle/join.py'))
    return '\n'.join(lead['joined'](root / p).expandtabs(2) for p in files)

def origin_source(parent,lead):
    origin='\n'.join(lead['joined'](parent/'design'/name) for name in ('packages.lsrk','bind.lsrk','origins.lsrk'))
    import re
    ops=['cl_package_band_line','cl_theme_packages_band','cl_theme_packages_span','cl_theme_token_span']
    origin='\n'.join([line for line in origin.splitlines() if line.startswith('const CL_DESIGN_')]+
        [re.search(r'(?m)^pub fn '+name+r'\([^\n]*\n(?:[ \t][^\n]*\n|\n)*',origin)[0] for name in ops])
    return origin

def token_dependencies(parent,lead,source):
    # Resolve only the tags, state, physical row and spelling operations.
    # Each is a normal shared input to the lead aggregate.
    import re
    import subprocess
    paths=['vendor/contract/syntax/'+n for n in ('shared','lex/text','lex/grammar_table','tree/state')]
    paths+=['vendor/forma/values/measure']
    paths+=['vendor/kernel/style/vendor/kernel/schema/'+n for n in ('rom','common','build/rows','vocabulary')]
    paths+=['tags/tables','tags/lookup','tags/valued','design_rows/vendor/kernel/style/lengths/theme','design_rows/inherit']
    extra='\n'.join(lead['joined'](parent/(p+'.lsrk')).expandtabs(2) for p in paths)
    functions=['cs_state_of','cl_tags_rows','cl_theme_inherit_kind','forma_kind_name']
    module=subprocess.run([sys.executable,'-B','-c',
        'from cli import reachable;import sys;sys.stdout.write(reachable(sys.stdin.read(),sys.argv[1:]))',
        *functions],input=extra,text=True,stdout=subprocess.PIPE,cwd=parent/'oracle',check=True)
    return module.stdout.replace('@export_abi\n','')

def library(parent=None):
    """Use the lead's production join, including its shared service definitions once."""
    parent = parent or root.parent
    lead = runpy.run_path(str(parent/'oracle/join.py'))
    files = [parent/'vendor/forma/types.lsrk']
    files.extend(parent/'vendor/forma'/(key+'.lsrk') for key in
                 ['core/name','core/lex','core/conditions','core/grammar','shared/design','shared/folding','shared/materialize'])
    files.extend(parent/'vendor/contract'/(key+'.lsrk') for key in contracts)
    files.extend(parent/'shared'/(name+'.lsrk') for name in services)
    files.extend(root/name for name in vendored+parts)
    origin=origin_source(parent,lead)
    source=lead['library'](extra=['table','number'])+'\n'+origin+'\n'+'\n'.join(lead['joined'](p).expandtabs(2) for p in files)

    source+='\n'+token_dependencies(parent,lead,source)
    # The graphics Plan writer owns the later keyframe operations.
    frames=lead['joined'](parent/'shared/frame_names.lsrk')
    source+='\n'+frames[:frames.index('fn cl_motion_find(')]
    # Flattening makes every public helper a Wasm host entry. Keep the
    # materializer's arenas inside the calling slice-based operations.
    for name in ('forma_materialize','forma_probe_fold'):
        signature='pub fn '+name+'('
        assert source.count(signature)==1,name
        source=source.replace(signature,'fn '+name+'(')
    return source

if __name__=='__main__':
    print(body() if sys.argv[1:] == ['--body'] else library())

def check_snapshots():
    """Require the published snapshot used by the shared foundation."""
    import style
    if style.flat.read_text() != style.qualified():
        raise RuntimeError('Flat style module differs from sibling provider')
    snapshots = root.parents[2]/'base/snapshot'
    latest = max(p for p in snapshots.iterdir() if p.name.isdigit())
    result = {}
    for file in sorted((root.parent/'vendor/base').glob('*.lsrk')):
        if file.read_bytes() != (latest/file.name).read_bytes():
            raise RuntimeError(f'{file.name} differs from base snapshot {latest.name}')
        result[file.name] = latest.name
        print('base', file.name, latest.name, flush=True)
    for name in vendored:
        file = root/name
        if file.read_bytes() != (root.parents[2]/'num'/file.name).read_bytes():
            raise RuntimeError(f'{name} differs from shared num')
    return result

def test_source():
    return '\n'.join((root/'oracle'/name).read_text() for name in ['replay.lsrk','document_tests.lsrk','document_bounds.lsrk','provider_tests.lsrk','written_tests.lsrk','service_tests.lsrk','kernel_tests.lsrk'])

def stage_services(work):
    """Exercise the sibling imports as well as the lead's flattened production build."""
    import shutil
    parent=root.parent
    lead=runpy.run_path(str(parent/'oracle/join.py'))
    for source in [parent/'types.lsrk',parent/'vendor/base/table.lsrk',
                   *(parent/'vendor/contract'/(key+'.lsrk') for key in contracts),
                   *(parent/'shared'/(name+'.lsrk') for name in services)]:
        shutil.copyfile(source,work/source.name)
    shutil.copyfile(parent/'vendor/forma/types.lsrk',work/'forma_types.lsrk')
    import subprocess
    subprocess.run([sys.executable,'-B','-c',
                    'from pathlib import Path; from shared import stage_forma; import sys; stage_forma(Path(".."),Path(sys.argv[1]))',
                    str(work.resolve())],cwd=parent/'oracle',check=True)
    subprocess.run([sys.executable,'-B','-c',
                    'from pathlib import Path; from cli import stage_cli; import sys; stage_cli(Path("..").resolve(),Path(sys.argv[1]))',
                    str(work.resolve())],cwd=parent/'oracle',check=True)
    (work/'checksum.lsrk').write_text((parent/'vendor/base/checksum.lsrk').read_text().replace('@export_abi\n',''))
    # Use the same folding module as the consumer so the book is one type.
    pf=work/'param_folded.lsrk'
    pf.write_text(pf.read_text().replace('"folding.lsrk"', '"forma_inputs.lsrk"'))
    import subprocess
    subprocess.run([sys.executable,'-B','-c',
        'from shared import stage_file_tokens; from pathlib import Path; import sys; stage_file_tokens(Path(sys.argv[1]),sys.stdin.read())',
        str(work.resolve())],input=library(),text=True,cwd=parent/'oracle',check=True)
    import re
    subprocess.run([sys.executable,'-B','-c',
        'from shared import stage_param_visit; from pathlib import Path; import sys; stage_param_visit(Path(sys.argv[1]),sys.stdin.read())',
        str(work.resolve())],input=library(),text=True,cwd=parent/'oracle',check=True)
    subprocess.run([sys.executable,'-B','-c',
        'from shared import stage_timing_sites; from pathlib import Path; import sys; stage_timing_sites(Path(sys.argv[1]),sys.stdin.read())',
        str(work.resolve())],input=library(),text=True,cwd=parent/'oracle',check=True)
    frame=(parent/'shared/frame_names.lsrk').read_text()
    module='from "forma_inputs.lsrk" import FormaFoldings, forma_folds_probe, forma_folds_timing\nfrom "file_tokens.lsrk" import cl_token_pair\n'
    (work/'frame_names.lsrk').write_text(module+frame[frame.index('// One Lowerer'):frame.index('pub fn cl_motion_find')])
    tokens=work/'file_tokens.lsrk'
    tokens.write_text(tokens.read_text().replace('fn cl_token_pair(','pub fn cl_token_pair('))
    subprocess.run([sys.executable,'-B','-c',
        'from shared import stage_scale_batch; from pathlib import Path; import sys; stage_scale_batch(Path(sys.argv[1]),sys.stdin.read())',
        str(work.resolve())],input=library(),text=True,cwd=parent/'oracle',check=True)
    for path in [work/'token_ops.lsrk',work/'rewrite_ops.lsrk',work/'timing_ops.lsrk',work/'scale_ops.lsrk']:
        prefix=path.stem+'_'
        module=path.read_text()
        for key in re.findall(r'(?m)^(?:pub )?record (\w+)',module):
            module=re.sub(r'\b'+key+r'\b','Cl'+path.stem.replace('_','')+key,module)
        sibling=work/({'token_ops':'file_tokens','rewrite_ops':'param_visit','timing_ops':'timing_sites','scale_ops':'scale_batch'}[path.stem]+'.lsrk')
        api=sibling.read_text()
        for key in re.findall(r'(?m)^pub fn (\w+)',module):
            module=re.sub(r'\b'+key+r'\b',prefix+key,module)
            api=re.sub(r'\b'+key+r'\b',prefix+key,api)
        sibling.write_text(api)
        path.write_text(module)
    # Select only the location operations. The unband formatter also
    # brings in a second copy of the base text and cursor definitions.
    none=next(line for line in (parent/'foundation/bytes.lsrk').read_text().splitlines() if line.startswith('const CL_NONE:'))
    (work/'origin_ops.lsrk').write_text('from "types.lsrk" import ClThemeOrigin\n'+none+'\n'+origin_source(parent,lead))
    # design.lsrk imports the policy from params. Keep that dependency
    # separate from the consumers, which themselves import design.lsrk.
    tokens=(root/'tokens.lsrk').read_text()
    start=tokens.index('pub fn cl_motion_tokens_and_var_tokens(')
    (work/'params.lsrk').write_text(tokens[start:tokens.index('\n\n',start)]+'\n')
    owners=(root/'owners.lsrk').read_text()
    start=owners.index('pub fn cl_params_symbolic(')
    imports=set()
    consumers=[owners[start:owners.index('\n\n',start)]]
    names=(root/'params.lsrk').read_text()
    consumers.append(names[:names.index('// A single marker')])
    rewrite=(root/'rewrite.lsrk').read_text()
    consumers.append(rewrite[:rewrite.index('// Unknown words')])
    declared=(root/'declared.lsrk').read_text()
    consumers.append(declared[declared.index('fn cl_params_ordinal'):declared.index('fn cl_params_control')])
    consumers.append((root/'index.lsrk').read_text().split('@export_abi')[0])
    scale=(root/'scale.lsrk').read_text()
    consumers.append(scale[scale.index('fn cl_params_scale_row'):scale.index('fn cl_params_tenths')])
    for name in parts:
        if name=='kernel.lsrk': continue
        path=root/name
        lines=path.read_text().splitlines()
        if not lines[0].startswith('from '): continue
        for line in lines:
            if line.startswith('from '):
                path_,symbols=line.split(' import ')
                imports.update(path_+' import '+sym.strip() for sym in symbols.split(','))
        consumers.append(lead['joined'](path))
    motion=(root/'motion.lsrk').read_text()
    consumers.append(motion[motion.index('pub fn cl_motion_is_row('):motion.index('\n\n')])
    core=lead['import_records'](lead['library']()+'\n'+(root/'text.lsrk').read_text())
    # forma_parser owns the same base ABI in this sibling build.
    import re
    fields=lead['joined'](parent/'vendor/base/fields.lsrk').expandtabs(2)
    assert core.count(fields)==1
    core=core.replace(fields,'')
    for name in re.findall(r'^pub record (\w+):',fields,re.M):
        if re.search(r'\b'+name+r'\b',core):
            imports.add('from "fields.lsrk" import '+name)
    checksum=lead['joined'](parent/'vendor/base/checksum.lsrk').expandtabs(2)
    assert core.count(checksum)==1
    core=core.replace(checksum,'')
    for name in ('base_fnv64','base_crc32'):
        if name in core or any(name in s for s in consumers):
            imports.add('from "checksum.lsrk" import '+name)
    for name in ['base_scalar' ,'base_validate','base_whitespace']:
        core,n=re.subn(r'(?m)^@export_abi\npub fn '+name+r'\([^\n]*\n(?:[ \t][^\n]*\n|\n)*','',core)
        assert n==1,name
        imports.add('from "forma_parser.lsrk" import '+name)
    imports.update(line for line in core.splitlines() if line.startswith('from '))
    body='\n'.join(line for line in core.splitlines() if not line.startswith('from '))
    shutil.copyfile(root/'vendor/kernel_api.lsrk', work/'kernel_api.lsrk')
    kernel=(root/'oracle/kernel_tests.lsrk').read_text()
    (work/'kernel.lsrk').write_text((root/'kernel.lsrk').read_text()+kernel)
    tests=test_source().removesuffix(kernel)
    tests=tests[tests.index('pub fn test_cl_params_probe_tables('):]
    (work/'consumer.lsrk').write_text('\n'.join([*sorted(imports),body,*consumers,tests]))
