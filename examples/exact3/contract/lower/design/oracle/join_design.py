from pathlib import Path
import sys, shutil, runpy, hashlib
root = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(root.parent / 'oracle'))
import join, shared

# Stage the lead's modules unchanged as siblings. The standalone root
# is design.lsrk, so its imported job module has a distinct file name.
modules={'occurrences':'shared/occurrences','expansion':'shared/expansion',
    'table':'vendor/base/table','design_state':'shared/design',
    'theme_store':'shared/theme','forma_types':'vendor/forma/types'}

modules.update({n:'shared/'+n for n in ('views','classes','filters','font_store','scans')})
modules.update(document='vendor/contract/syntax/shared/document',syntax_index='shared/syntax_index')
modules.update(asset_catalog='shared/asset_catalog',source_map='shared/source_map',role_store='shared/role_store')
modules.update({n:'vendor/contract/types/shared/'+n for n in ('lexical','inferred','checked','component_lookup')})
staged=['font_ops','inherit_ops','scan_ops','role_ops','origin_ops']

def siblings():
    return [n+'.lsrk' for n in [*modules,*staged,'params','types']]

def fingerprints(work):
    return {n:hashlib.sha256((work/n).read_bytes()).hexdigest() for n in siblings()}

def build(work):
    for name,path in modules.items():
        shutil.copyfile(root.parent/(path+'.lsrk'),work/(name+'.lsrk'))
    shared.stage_inherit(root.parent,work)
    shared.stage_scan(root.parent,work)
    rows=root.parent/'design_rows'
    font_ops=join.library()+'\n'+join.joined(rows/'retention.lsrk')+'\n'+join.joined(rows/'rows.lsrk')
    (work/'font_ops.lsrk').write_text(shared.reachable(join.import_records(font_ops),
        ['cl_rows_fonts_of','cl_rows_font_row']))
    shared.stage_source_map(root.parent,work)
    for child in ('source_map','origin_ops'):
        path=work/(child+'.lsrk')
        text=path.read_text()
        for name in ('cl_theme_token_span','cl_package_band_line','cl_theme_packages_band','cl_package_unband','cl_theme_packages_span'):
            text=text.replace(name,'origin_'+name)
        path.write_text(text.replace('BaseCursor','ClOriginCursor'))
    shared.stage_roles(root.parent,work)
    for child in ('role_ops','role_store'):
        path=work/(child+'.lsrk')
        path.write_text(path.read_text().replace('cl_theme_role_named','cl_design_role_lookup').replace('BaseCursor','ClRoleCursor').replace('pub fn ks_word','fn ks_word'))
    # The lead's scan module calls our own export. Qualify only that
    # dependency in the sibling graph, where the root also exports it.
    for child in ('scans','scan_ops'):
        path=work/(child+'.lsrk')
        path.write_text(path.read_text().replace('cl_theme_retained_scan','cl_design_scan_policy'))
    params=runpy.run_path(str(root.parent/'params/oracle/join.py'))['library']()
    # Params now also consumes the shared design job. Stage only its
    # exported policy and the base helpers used in this root to avoid a cycle.
    roots='cl_motion_tokens_and_var_tokens base_append base_compare base_padded base_scalar base_validate base_whitespace'.split()
    (work/'params.lsrk').write_text(shared.reachable(join.import_records(params),roots))
    for name in staged:
        path=work/(name+'.lsrk')
        path.write_text(path.read_text().replace('pub record BaseCursor:', 'record BaseCursor:').replace('pub fn base_', 'fn base_').replace('@export_abi\n',''))
    shutil.copy(root.parent/'types.lsrk',work/'types.lsrk')
    body = '\n'.join(join.joined(root/p) for p in (root/'sources.txt').read_text().split())
    schema = root.parent/'vendor/kernel/style/vendor/kernel/schema'
    roles = '\n'.join(join.joined(schema/(p+'.lsrk')).expandtabs(2)
                      for p in ('types','rom','common','build/rows'))
    text = '\n'.join([roles, join.joined(root.parent/'types.lsrk'),
                      join.joined(root.parent/'foundation/bytes.lsrk'),
                      join.joined(root.parent/'vendor/forma/core/name.lsrk').expandtabs(2),
                      join.joined(root.parent/'vendor/kernel/style/words.lsrk').expandtabs(2),
                      join.joined(root.parent/'params/text.lsrk'), body])
    imports=[line for line in (root/'imports.txt').read_text().splitlines() if line.startswith('from ')]
    return '\n'.join(imports)+'\n'+join.import_records(text)
if __name__=='__main__':
    print(build(Path.cwd()))
