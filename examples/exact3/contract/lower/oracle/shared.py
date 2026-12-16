"""Compile each shared service as a sibling of its consumer on both targets."""
import hashlib
from pathlib import Path
import os
import re
import runpy
import shutil
from cli import check_cli, declarations, normalized, plan_imports, reachable, stage_cli
from parity_report import parity_report
from linked_style import check_linked_style
from join import import_records, joined, library


# Plan's typed tables and constructors are private to its source join.
PLAN_ROWS=('plan/types','plan/schema/wire','plan/schema/rows','plan/generated/typed')


def private(body):
    return re.sub(r'^pub ', '', body, flags=re.M)


def stage_admission(work):
    """The assembler and row codec predate Plan's shared record module."""
    _,records=declarations((work/'records.lsrk').read_text().expandtabs(2))
    for module in ('expressions','bindings'):
        path=work/(module+'.lsrk')
        imports,header,body=plan_imports(module,path.read_text(),records)
        if module=='bindings':
            layout=declarations(body)[1]['PLAN_LAYOUT_BINDINGS'].splitlines()[0]
            assert layout in (work/'tables.lsrk').read_text().splitlines()
            imports=('from "records.lsrk" import PlanBytes, PlanTable, PlanBindingKind, PlanBindingsRow, PlanCode\n'
                     'from "rows.lsrk" import plan_rows_new, plan_rows_fits\n'
                     'from "tables.lsrk" import plan_bindings_append, plan_bindings_read\n')
            body=layout+'\n'+body[body.index('pub record ClBindingBatch:'):]
        path.write_text(imports+header+body)


def builder_sources(src, source):
    """Match the common declarations of the assembler and published builder."""
    modules=[src/'vendor/plan/shared'/(key+'.lsrk') for key in ('records','builder')]
    text='\n'.join(joined(path).expandtabs(2) for path in modules)
    roots=[]
    for path in sorted((src/'shared').glob('*.lsrk')):
        if path.stem.endswith('_test'):
            continue
        for line in path.read_text().splitlines():
            if line.startswith('from "builder.lsrk" import '):
                roots.extend(line.split(' import ')[1].split(', '))
    # These are callback targets for the active job, including the node
    # path that attaches an existing binding range without appending it.
    roots.extend('plan_builder_'+kind for kind in (
        'new', 'region', 'node', 'node_attached', 'axis', 'theme_token', 'theme_entry',
        'component_def', 'component_def_frame', 'component_use', 'component_use_frame',
        'component_slot', 'route', 'route_param', 'redirect', 'route_guard_full',
        'set_route_policy', 'set_route_presentation', 'set_route_pages', 'set_router',
        'route_split', 'route_split_bounds', 'route_inspector', 'route_window'))
    _,active=declarations(source)
    _,selected=declarations(reachable(text,roots))
    for name in selected.keys() & active.keys():
        # The joined base and Plan modules also expose host entry points.
        if normalized(selected[name])!=normalized(active[name]).removeprefix('@export_abi\n'):
            raise ValueError(f'Plan builder disagrees with joined declaration {name}')
    suffix='\n'.join(private(body) for key,body in selected.items() if key not in active)
    return modules,suffix


def service_source():
    from groups import assemble
    return import_records(assemble()[0])


def stage_frame_names(work,source):
    roots=['cl_token_pair','cl_text','cl_put','cl_svg_frame_duplicate','cl_graphics_frames']
    body=reachable(source,roots).replace('@export_abi\n','')
    for key in roots:
        body=re.sub('^fn '+key+r'\(', 'pub fn '+key+'(', body, flags=re.M)
    (work/'motion_name_ops.lsrk').write_text(body)


def stage_guard_names(work,source):
    roots=['cs_norm_get','cs_norm_len','cs_guard_root_resources','cs_norm_read','cl_routes_guard_row']
    body=reachable(source,roots).replace('@export_abi\n','')
    for key in roots:
        body=re.sub('^fn '+key+r'\(', 'pub fn '+key+'(', body, flags=re.M)
    # Keep one empty separator regardless of which helper follows the
    # last selected declaration in the combined translation unit.
    (work/'guard_ops.lsrk').write_text(body.rstrip('\n')+'\n\n')


def stage_vocabulary_job(work,source):
    roots=['cl_vocab_build_scan','cl_vocab_build_field','cl_vocab_build_default',
           'cl_vocab_build_image_hint','cl_vocab_style_hosts','cl_editor_grammar_check_source',
           'cl_vocab_char','cl_put','sc_len','sc_group','sc_row','sc_field']
    body=reachable(source,roots).replace('@export_abi\n','')
    for key in roots:
        body=re.sub('^fn '+key+r'\(', 'pub fn '+key+'(', body, flags=re.M)
    (work/'vocabulary_ops.lsrk').write_text(body)


def stage_atom_rows(work,source):
    roots=['cl_styles_atom_style','cl_styles_atom_store','cl_styles_atom_pack',
           'cl_styles_atom_rows','cl_styles_atom_capacity']
    body=reachable(source,roots).replace('@export_abi\n','')
    (work/'atom_ops.lsrk').write_text(body)


def stage_timing_sites(work,source):
    body=reachable(source,['cl_motion_text','cl_motion_is_row']).replace('@export_abi\n','')
    (work/'timing_ops.lsrk').write_text(body)


def stage_scale_batch(work,source):
    roots=['cl_token_pair','cl_text','cl_scale_values','cl_scale_column','cl_scale_request',
           'cl_scale_plan','cl_scale_evaluate','cl_scale_finish','cl_scale_shadow_reason',
           'cl_scale_refusal','cl_scale_expanded','cl_scale_place']
    body=reachable(source,roots).replace('@export_abi\n','')
    for key in roots:
        body=re.sub('^fn '+key+r'\(', 'pub fn '+key+'(', body, flags=re.M)
    (work/'scale_ops.lsrk').write_text(body)


def stage_hints(work,source):
    roots=['cl_vocab_hint_request','cl_vocab_hints','cl_vocab_open_set','cl_lint_unknown_tag',
           'cl_lint_unknown_attr','cl_tags_entry','cl_native_tag','cl_tags_tag','cl_is_module_tag',
           'cl_styles_class_check','cl_fields_placeholder_hint','cl_lint_css_hint',
           'cl_lint_active_migration_hint','cl_text']
    body=reachable(source,roots).replace('@export_abi\n','')
    for key in roots:
        body=body.replace('\nfn '+key+'(', '\npub fn '+key+'(')
    (work/'hint_ops.lsrk').write_text(body)


def stage_dataset_writer(src,work,source):
    roots=['cl_dataset_typed_resume','cl_dataset_binding_resume','cl_text','CL_NONE']
    body=reachable(source,roots).replace('@export_abi\n','')
    attach=declarations(source)[1]['cl_dataset_attach']
    imports='from "bindings.lsrk" import ClBindingBatch, cl_bind_push\n'
    text=imports+body.replace('\nfn cl_text(', '\npub fn cl_text(')+'\npub '+attach
    (work/'dataset_ops.lsrk').write_text(text)
    # Keep one Plan record owner. Select only the builder operations
    # used by this writer and its caller in the direct tests.
    keys=['plan_asm_new','plan_builder_str','plan_asm_str','plan_asm_native_props',
          'plan_asm_finish','plan_builder_code','plan_strings_new','plan_asm_bool']
    builder=(src/'vendor/plan/shared/builder.lsrk').read_text().expandtabs(2)
    _,records=declarations((src/'vendor/plan/shared/records.lsrk').read_text().expandtabs(2))
    imports,header,body=plan_imports('dataset_plan',reachable(''.join(records.values())+builder,keys),records)
    (work/'dataset_plan.lsrk').write_text(imports+header+body)


def stage_origin_job(work,source):
    roots=['cl_col_read_index','cl_origin_has_write','cl_origin_subject','cl_declare_origin',
           'cl_col_draft','cl_col_finalize','cl_origin_encode']
    body=reachable(source,roots).replace('@export_abi\n','')
    (work/'origin_job_ops.lsrk').write_text(body)


def stage_host_rows(work,source):
    roots=['cl_control_roles_all','cl_icons_described','cl_assets_origin','cl_put','cl_text']
    body=reachable(source,roots).replace('@export_abi\n','')
    for key in ('cl_put', 'cl_text'):
        body=body.replace('\nfn '+key+'(', '\npub fn '+key+'(')
    (work/'host_ops.lsrk').write_text(body)


def stage_element_scope(work,source=None):
    if source is None:
        source=service_source()
    roots=['cl_attrs','cl_attrs_target','cl_tags_entry','cl_handlers','cl_fields_placeholder_refusal']
    body=reachable(source,roots).replace('@export_abi\n','')
    body=body.replace('pub fn base_', 'fn base_')
    (work/'element_ops.lsrk').write_text(body)


def stage_collection_args(src, work):
    deps=('collections/flow', 'collections/refusals', 'vocabulary/tables', 'vocabulary/editor_grammar', 'vocabulary/vocab')
    text=library()+'\n'+'\n'.join(joined(src/(key+'.lsrk')) for key in deps)
    body=reachable(import_records(text),['cl_check_collection','cl_col_refusal','cl_vocab_collection_edge_refusal'])
    body=body.replace('\nfn cl_put(','\npub fn cl_put(')
    # The message store already imports text.lsrk. Keep the common
    # helpers internal here so each symbol has only one native export.
    body=body.replace('pub fn base_', 'fn base_')
    (work/'collection_ops.lsrk').write_text(body.replace('@export_abi\n',''))


def stage_param_visit(work,params):
    # The rewrite visitor uses the original scanner and token spelling.
    body=reachable(import_records(params),['cl_params_found','cl_params_token_name','cl_params_scoped'])
    for name in ('cl_put','cl_text'):
        body=body.replace(f'\nfn {name}(',f'\npub fn {name}(')
    (work/'rewrite_ops.lsrk').write_text(body.replace('@export_abi\n',''))


def stage_file_tokens(work,source=None):
    # Use the same state parser, tag expansion, Forma spelling and physical
    # row predicates as the production join. Include the two consumers.
    if source is None:
        source=service_source()
    roots=('base_append', 'base_write_le', 'cs_state_of', 'cl_motion_is_row', 'cl_tags_rows', 'cl_theme_inherit_kind',
           'cl_var_tokens_tokens_from_parsed', 'forma_kind_name',
           'cl_var_tokens_rewrite', 'cl_var_tokens_refusal')
    body=reachable(source,roots)
    (work/'token_ops.lsrk').write_text(body.replace('@export_abi\n',''))


def stage_forma(src,work):
    # Lower already publishes design.lsrk. Keep the unmodified Forma
    # inputs in one sibling with their two external imports.
    folder=src/'vendor/forma/shared'
    shutil.copyfile(folder/'forma_parser.lsrk',work/'forma_parser.lsrk')
    paths=[folder/(name+'.lsrk') for name in ('design','folding','materialize')]
    imports=''.join(line for path in paths for line in path.read_text().splitlines(True)
                    if line.startswith(('from "forma_types.lsrk"', 'from "forma_parser.lsrk"')))
    (work/'forma_inputs.lsrk').write_text(imports+'\n'.join(joined(p) for p in paths))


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


def route_sources(src):
    # Use the same exact-route implementation and typed expansion in
    # the sibling and production joins. The shared algebra helpers are
    # already supplied by attributes in both.
    files=[src/'vendor/route'/(n+'.lsrk') for n in
           ('vendor/location/store','vendor/location/url','values','location','table','index','codec')]
    files.extend(src/'vendor/contract/types/routes'/(n+'.lsrk') for n in ('table','path'))
    text='\n'.join(joined(f).expandtabs(2) for f in files)
    return files,reachable(text,['ct_routes_expand_path']).replace('@export_abi\n','')


def stage_route_lower(src, work):
    _,typed=route_sources(src)
    deps=['attributes/vendor/contract/types/algebra/support','tags/validation',
          'attributes/shared','attributes/routes']
    text=library()+'\n'+'\n'.join(joined(src/(key+'.lsrk')).expandtabs(2) for key in deps)
    ops=reachable(import_records(text+'\n'+typed),['ct_routes_expand_path','cl_compile_path',
                  'cl_routes_guard_chain','cl_routes_guard_row'])
    (work/'route_ops.lsrk').write_text(ops.replace('@export_abi\n',''))


def stage_thunk_index(src,work):
    text=library()+'\n'+joined(src/'sites/choices.lsrk')
    ops=reachable(import_records(text),['cl_selection_index','cl_selection_lookup'])
    (work/'thunk_ops.lsrk').write_text(ops.replace('@export_abi\n',''))


def stage_fold_sources(src,work):
    text=library()+'\n'+'\n'.join(joined(src/(key+'.lsrk')) for key in
                                ('tags/validation','styles/state_fold','sites/choices'))
    ops=reachable(import_records(text),['cl_styles_state_source','cl_selection_choose'])
    (work/'fold_ops.lsrk').write_text(ops.replace('@export_abi\n',''))


def stage_term_emit(src, work):
    text='\n'.join(joined(src/'term'/(key+'.lsrk')) for key in ('tables','coverage','warnings'))
    (work/'term_emit_ops.lsrk').write_text(reachable(text,['cl_termination_warning_id']))


def stage_asset_read(src, work):
    text='\n'.join(joined(src/'assets'/(key+'.lsrk')) for key in ('bundled','confined'))
    ops=reachable(text,['cl_assets_file_begin','cl_assets_request','cl_icons_read_confined'])
    (work/'asset_ops.lsrk').write_text(ops.replace('@export_abi\n',''))


def stage_component_names(src, work):
    files=['anatomy/snapshot','anatomy/component','components/names']
    text=library()+'\n'+'\n'.join(joined(src/(key+'.lsrk')) for key in files)
    _,parts=declarations(text)
    text=text.replace(parts['base_validate'],'')
    ops=reachable(import_records(text),['cl_check_anatomy','cl_components_def_name'])
    imports='from "text.lsrk" import base_validate\n'
    (work/'component_name_ops.lsrk').write_text(imports+ops.replace('@export_abi\n',''))


def stage_equality(src, work):
    group=src/'components'
    thunks=(group/'thunks.lsrk').read_text()
    imports=''.join(line for line in thunks.splitlines(True) if line.startswith('from '))
    text=library()+'\n'+joined(group/'vertices.lsrk')+'\n'+joined(group/'thunks.lsrk')
    body=reachable(import_records(text),['cl_components_type_ids','cl_sharing_thunks'])
    (work/'equality_ops.lsrk').write_text(imports+body.replace('@export_abi\n',''))


def stage_row_check(src, work):
    group=src/'design_rows'
    text=library()+'\n'+'\n'.join(joined(group/(key+'.lsrk')) for key in ('retention','query','services'))
    (work/'row_ops.lsrk').write_text(reachable(import_records(text),['cl_rows_service']))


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


CHECKED_MODULES = ['contract/syntax/shared/'+name for name in ('document','expanded','equality','calls','expand_views','derive','action_roots')] + [
    'contract/types/shared/'+name for name in
    ('lexical','inferred','checked','checked_shapes','ternaries','component_lookup')]


# These services can test a short output limit directly, without
# injecting a failed push into the source in service_faults.py.
JOB_LIMITS = {'instance_parts':2,'call_edges':3,'scan_rows':2,'term_findings':1,
              'forma_roles':2,'edit_tags':1}


def verify_sweep_inputs(src, work):
    # Check the staged modules, including generated sibling selections,
    # without reading test results back from evidence.json.
    from tool_identity import identity
    tool=identity()
    values={'compiler':tool['pins']['laser'], 'laser':tool['compiler_sha256'],
            'checker':tool['checker_sha256']}
    lines=(src/'oracle/mutation-inputs.tsv').read_text().splitlines()
    if not lines or lines[0]!='input\tidentity':
        raise ValueError('invalid mutation input manifest')
    expected=dict(line.split('\t') for line in lines[1:])
    if len(expected)!=len(lines)-1:
        raise ValueError('duplicate mutation input')
    pending=['oracle/job_faults.py','oracle/shared_wasm.js','oracle/service_faults.js','oracle/service_faults.py',
             'staged/fields.lsrk']
    for name in ('param_folded','file_tokens','element_attrs','pool','param_visit','collection_args','element_scope','host_rows','origin_job','dataset_writer','hints','scale_batch','frame_names','timing_sites','atom_rows','vocabulary_job','guard_names',*JOB_LIMITS):
        pending.extend((f'staged/{name}.lsrk',f'staged/{name}_test.lsrk',
                        f'oracle/{name}_faults.lsrk'))
    while pending:
        key=pending.pop()
        if key in values:
            continue
        path=work/key[7:] if key.startswith('staged/') else src/key
        data=path.read_bytes()
        values[key]=hashlib.sha256(data).hexdigest()
        if key.endswith('.lsrk'):
            pending.extend('staged/'+file for file in
                           re.findall(r'^from "([^"]+)" import ',data.decode(),re.M))
    changed=[key for key in values.keys()|expected.keys() if values.get(key)!=expected.get(key)]
    if changed:
        raise SystemExit('Shared mutation inputs changed: '+', '.join(sorted(changed)))
    print('Shared mutation inputs matched',len(values),'identities',flush=True)


def check_vocabulary_render(run, src, work, laser):
    """Compare every byte to the pin's unmodified build.rs output."""
    oracle=src/'oracle'
    tags=Path(os.environ['RUST_TREE'])/'contract/lower/src/tags.rs'
    for suffix in ('lsrk','rs'):
        name='vocabulary_render.'+suffix
        shutil.copyfile(oracle/name,work/name)
    run(laser,'build','vocabulary_render.lsrk','--release','--lean','--static-lib',
        'libvocabulary_render.a','--emit-abi','vocabulary_render_abi',log='vocabulary_render_build')
    run('rustc','--edition=2024','vocabulary_render.rs','-L','.','-l','static=vocabulary_render',
        log='vocabulary_render_rustc')
    run(work/'vocabulary_render',tags,log='vocabulary_render_probe')
    output=(work/'rendered_vocabulary.rs').read_bytes()
    digest=hashlib.sha256(output).hexdigest()
    if len(output)!=17461 or digest!='350d81db485eddad090c3a0cf4f3affb24f954cf6982193a9ab5f151dafe85a9':
        raise ValueError(f'K vocabulary differs from build.rs at the pin ({len(output)} bytes, {digest})')
    print('All seven declarations and capacity retry passed',flush=True)
    return dict(bytes=len(output),sha256=digest,tags_sha256=hashlib.sha256(tags.read_bytes()).hexdigest())


def shared_checks(run, src, work, laser):
    from consumer_services import stage_consumers
    stage_consumers(src,work)
    for key in [*CHECKED_MODULES, 'contract/syntax/shared/action_kernel']:
        module=src/'vendor'/(key+'.lsrk')
        shutil.copyfile(module,work/('syntax_equality.lsrk' if module.stem=='equality' else module.name))
    for key in ('records','builder','rows','tables'):
        path=src/'vendor/plan/shared'/(key+'.lsrk')
        shutil.copyfile(path,work/path.name)
    stage_expressions(src,work)
    stage_inherit(src,work)
    stage_scan(src,work)
    stage_row_check(src,work)
    stage_equality(src,work)
    stage_component_names(src,work)
    stage_asset_read(src,work)
    stage_thunk_index(src,work)
    stage_fold_sources(src,work)
    stage_term_emit(src,work)
    stage_route_lower(src,work)
    stage_forma(src,work)
    source=service_source()
    stage_file_tokens(work,source)
    stage_element_scope(work,source)
    stage_host_rows(work,source)
    stage_origin_job(work,source)
    stage_hints(work,source)
    stage_scale_batch(work,source)
    stage_timing_sites(work,source)
    stage_atom_rows(work,source)
    stage_vocabulary_job(work,source)
    stage_guard_names(work,source)
    stage_frame_names(work,source)
    stage_dataset_writer(src,work,source)
    stage_style_check(src,work)
    stage_anatomy(src,work)
    stage_roles(src,work)
    stage_source_map(src,work)
    stage_publish(src,work)
    shutil.copyfile(src/'vendor/base/table.lsrk',work/'table.lsrk')
    shutil.copyfile(src/'vendor/base/checksum.lsrk',work/'checksum.lsrk')
    shutil.copyfile(src/'vendor/forma/shared/folding.lsrk',work/'folding.lsrk')
    shutil.copyfile(src/'vendor/base/text.lsrk',work/'text.lsrk')
    shutil.copyfile(src/'vendor/forma/types.lsrk',work/'forma_types.lsrk')
    folder=src/'shared'
    for path in folder.glob('*.lsrk'):
        shutil.copyfile(path,work/path.name)
    stage_bindings(src,work)
    stage_admission(work)
    stage_cli(src,work)
    params=runpy.run_path(str(src/'params/oracle/join.py'))['library']()
    (work/'params.lsrk').write_text(reachable(import_records(params),['cl_motion_tokens_and_var_tokens']))
    stage_param_visit(work,params)
    stage_collection_args(src,work)
    verify_sweep_inputs(src, work)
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
        driver=[src/'oracle/service_faults.py',name]
        if name in JOB_LIMITS:
            driver=[src/'oracle/job_faults.py',name,str(JOB_LIMITS[name])]
        faults=run('python3','-B',*driver,log=name+'_faults').stdout.splitlines()[-1]
        print(faults,flush=True)
        results[name]=dict(tests=names,faults=faults,wasm_approved=approved,wasm_residual=total-approved,
                           sha256=hashlib.sha256((folder/(name+'.lsrk')).read_bytes()).hexdigest(),
                           tests_sha256=hashlib.sha256(text.encode()).hexdigest())
        if name.startswith('cli_'):
            deps={'cli_plan':['lower_ops','types'], 'cli_app':['lower_ops','types','cli_plan'],
                  'cli_result':['cli_plan','cli_app','cli_sites','types','lower_ops','sites_ops',
                                'document','checked','builder','records','tables','rows','effects_ops'],
                  'cli_sites':['sites_ops','types','document'],
                  'cli_rows':['rows_ops','types','table'], 'cli_params':['params_ops','types']}[name]
            results[name]['siblings']={dep:hashlib.sha256((work/(dep+'.lsrk')).read_bytes()).hexdigest()
                                       for dep in [*deps,'fields']}
    # A shared native export collision is invisible to individual consumers.
    results['vocabulary_job']['render']=check_vocabulary_render(run,src,work,laser)
    results['cli_plan']['combined_consumer']=check_cli(src,work)
    results['style_check']['linked_consumer']=check_linked_style(work/'atom_consumer')
    return results
