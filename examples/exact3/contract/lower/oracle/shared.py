"""Compile each shared service as a sibling of its consumer on both targets."""
import hashlib
import re
import runpy
import shutil
from cli import check_cli, reachable, stage_cli
from parity_report import parity_report
from join import import_records, joined, library


# Plan's typed tables and constructors are private to its source join.
PLAN_ROWS=('plan/types','plan/schema/wire','plan/schema/rows','plan/generated/typed')


def stage_bindings(src, work):
    parts=[src/'vendor'/(name+'.lsrk') for name in PLAN_ROWS]
    parts.append(src/'shared/bindings.lsrk')
    (work/'bindings.lsrk').write_text('\n'.join(p.read_text().expandtabs(2) for p in parts))


def stage_expressions(src, work):
    """Use exactly the expressions group's recipe for the imported assembler."""
    group=src/'expressions'
    prefix=library(extra=(group/'base.txt').read_text().splitlines())+'\n'
    parts=(group/'sources.txt').read_text().splitlines()
    body='\n'.join(joined(group/p).expandtabs(2) for p in parts)
    shutil.copyfile(src/'types.lsrk',work/'types.lsrk')
    (work/'expressions.lsrk').write_text(import_records(prefix+body))


def stage_inherit(src, work):
    """Reuse the design_rows partition and its exact kernel style predicates."""
    folder=src/'design_rows'
    text=library()+'\n'
    text+=runpy.run_path(str(folder/'oracle/deps.py'))['deps']()+'\n'
    for name in ('vendor/kernel/style/lengths/theme.lsrk','inherit.lsrk'):
        text+=joined(folder/name).expandtabs(2)+'\n'
    (work/'inherit_ops.lsrk').write_text(reachable(import_records(text),['cl_theme_inherit_partition']))


def stage_scan(src, work):
    text=library()+'\n'+joined(src/'design/retained.lsrk')
    (work/'scan_ops.lsrk').write_text(reachable(import_records(text),['cl_theme_retained_scan']))


def stage_publish(src, work):
    names=('components/regions','components/sharing','components/registry',
           'components/catalog','graphics/tags','graphics/hoist')
    text=library()+'\n'+'\n'.join(joined(src/(name+'.lsrk')) for name in names)
    ops=['cl_sharing_region','cl_sharing_receipt','cl_sharing_registry',
         'cl_svg_constant_children','cl_svg_hoist']
    (work/'publish_ops.lsrk').write_text(reachable(import_records(text),ops))


def stage_source_map(src, work):
    text=library()+'\n'+'\n'.join(joined(src/'design'/filename)
                                   for filename in ('packages.lsrk','bind.lsrk','origins.lsrk'))
    ops=['cl_theme_token_span','cl_package_band_line','cl_theme_packages_band','cl_package_unband']
    (work/'origin_ops.lsrk').write_text(reachable(import_records(text),ops))


def stage_roles(src, work):
    from groups import vendor_deps
    files=[src/'vendor'/(k+'.lsrk') for k in vendor_deps['styles'] if k.startswith('kernel/')]
    files.extend([src/'vendor/kernel/style/words.lsrk',src/'design/roles.lsrk',
                  src/'vocabulary/editor_grammar.lsrk',src/'vocabulary/vocab.lsrk'])
    text=library()+'\n'+'\n'.join(joined(f).expandtabs(2) for f in files)
    ops=['cl_theme_role_named','cl_vocab_takes_roles','cl_vocab_color_roles']
    (work/'role_ops.lsrk').write_text(reachable(import_records(text),ops))


def stage_anatomy(src, work):
    text=library()+'\n'+'\n'.join(joined(src/'anatomy'/filename)
                                   for filename in ('parts.lsrk','snapshot.lsrk'))
    ops=['cl_anatomy_check','cl_button_part','cl_anatomy_slot_slot_chains_from_ir']
    (work/'anatomy_ops.lsrk').write_text(reachable(import_records(text),ops))


def stage_style_check(src, work):
    # Select just the values entry points used by the shared callback.
    from groups import sources, vendor_deps
    deps=[src/'vendor'/(k+'.lsrk') for k in vendor_deps['styles'] if k.startswith(('kernel/','num/'))]
    text=library()+'\n'+'\n'.join(joined(p).expandtabs(2) for p in deps+[src/'locales/projection.lsrk']+sources(src/'values'))
    ops=['cl_values_check_style_value','cl_values_check','cl_values_style_tasks','cl_values_check_gap_results']
    (work/'style_ops.lsrk').write_text(reachable(import_records(text),ops))


CHECKED_MODULES = ['contract/syntax/shared/document'] + [
    'contract/types/shared/'+name for name in
    ('lexical','inferred','checked','checked_shapes','ternaries')]


def shared_checks(run, src, work, laser):
    for key in CHECKED_MODULES:
        module=src/'vendor'/(key+'.lsrk')
        shutil.copyfile(module,work/module.name)
    stage_expressions(src,work)
    stage_inherit(src,work)
    stage_scan(src,work)
    stage_style_check(src,work)
    stage_anatomy(src,work)
    stage_roles(src,work)
    stage_source_map(src,work)
    stage_publish(src,work)
    shutil.copyfile(src/'vendor/base/table.lsrk',work/'table.lsrk')
    shutil.copyfile(src/'vendor/base/text.lsrk',work/'text.lsrk')
    shutil.copyfile(src/'vendor/forma/types.lsrk',work/'forma_types.lsrk')
    folder=src/'shared'
    for path in folder.glob('*.lsrk'):
        shutil.copyfile(path,work/path.name)
    stage_bindings(src,work)
    stage_cli(src,work)
    params=runpy.run_path(str(src/'params/oracle/join.py'))['library']()
    (work/'params.lsrk').write_text(reachable(import_records(params),['cl_motion_tokens_and_var_tokens']))
    results={}
    for path in sorted(folder.glob('*_test.lsrk')):
        text=path.read_text()
        names=re.findall(r'^pub fn (test_cl_\w+)\(',text,re.M)
        assert names
        name=path.stem.removesuffix('_test')
        result=parity_report(run(laser,'test','--json',path.name,log=name+'_native').stdout, path.name, names)
        assert '3-arm parity' in result and f'{len(names)}/{len(names)} passed' in result
        print(result.strip(),flush=True)
        (work/'suite.lsrk').write_text(text)
        build=run(laser,'build','suite.lsrk','--target=wasm32','--release','--lean',
                  *[arg for n in names for arg in ('--wasm-export','laser_'+n)],log=name+'_build').stdout
        approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',build).groups())
        output=run('node',src/'oracle/shared_wasm.js',str(len(names)),log=name+'_wasm').stdout
        print(name,output.strip(),flush=True)
        faults=run('python3','-B',src/'oracle/service_faults.py',name,log=name+'_faults').stdout.splitlines()[-1]
        print(faults,flush=True)
        results[name]=dict(tests=names,faults=faults,wasm_approved=approved,wasm_residual=total-approved,
                           sha256=hashlib.sha256((folder/(name+'.lsrk')).read_bytes()).hexdigest(),
                           tests_sha256=hashlib.sha256(text.encode()).hexdigest())
        if name.startswith('cli_'):
            deps={'cli_plan':['lower_ops','types'], 'cli_app':['lower_ops','types','cli_plan'],
                  'cli_sites':['sites_ops','types','document'],
                  'cli_rows':['rows_ops','types','table'], 'cli_params':['params_ops','types']}[name]
            results[name]['siblings']={dep:hashlib.sha256((work/(dep+'.lsrk')).read_bytes()).hexdigest()
                                       for dep in [*deps,'fields']}
    # A shared native export collision is invisible to individual consumers.
    results['cli_plan']['combined_consumer']=check_cli(src,work)
    return results
