import re, shutil, os
from pathlib import Path

def join(w):
    lead=Path(os.environ.get('PREBUILT_LEAD','..'))
    shutil.copyfile(lead/'types.lsrk',w/'types.lsrk')
    deps=[
        ('shared/building.lsrk','at_building_release'),
        ('vendor/base/radix.lsrk','base_nibble base_hex_digit base_padded'),
        ('vendor/base/json.lsrk','BASE_JSON_HEX base_escape base_quote'),
        ('vendor/base/digest.lsrk','base_SHA256_K_ROM base_rotr32 base_sha256_compress base_sha256_init_state base_pad256'),
        ('vendor/base/text.lsrk','base_compare base_find base_scalar base_validate BASE_PAGES BASE_FLAGS base_flags base_whitespace base_emit base_encode_scalar'),
        ('catalogue_inputs/recipe.lsrk','AtCiCursor at_ci_add at_ci_copy at_ci_equal at_ci_prefix at_catalogue_declared'),
        ('catalogue_inputs/inputs.lsrk','at_catalogue_build_environment'),
        ('selection/registry.lsrk','AT_GRID_HEADER AT_GRID_SWIFT at_registry_add'),
        ('selection/grid.lsrk','at_selection_link_border_grid'),
    ]
    deps.extend([
        ('vendor/base/radix.lsrk','base_hex4 base_hex4_strict'),
        ('vendor/base/json.lsrk','base_unit base_unquote'),
        ('vendor/base/number.lsrk','base_digits'),
        ('devices/common.lsrk','at_devices_bad at_devices_put at_devices_decimal at_devices_same'),
    ])
    src=[]
    for path, names in deps:
        data=(lead/path).read_text()
        data=re.sub('^(  )+',lambda m:'\t'*(len(m[0])//2),data,flags=re.M)
        blocks={m[1]:m[0] for m in re.finditer(r'^(?:pub )?(?:record|const|fn) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*',data,re.M)}
        src.extend(blocks[n] for n in names.split())
    imports=['from "types.lsrk" import AtSpan, AtLedgerEntry']
    for path in ['vendor/base/pull.lsrk','devices/values.lsrk']:
        src.append(re.sub('^from .*','',(lead/path).read_text(),flags=re.M))
    for module in ['names','io','ledger','map']:
        data=(lead/'symbols'/(module+'.lsrk')).read_text()
        src.append(re.sub('^from .*','',data,flags=re.M))
    shared=set()
    for name in Path("order").read_text().splitlines():
        if name=="wire.lsrk": continue  # Full plan provider is compiled by the joined build.
        data=Path(name).read_text()
        if 'from "ignore.lsrk"' in data:
            src.append(re.sub('^from .*','',Path('vendor/base/ignore.lsrk').read_text(),flags=re.M))
            data=re.sub('^from "ignore.lsrk".*','',data,flags=re.M)
        for module in re.findall('^from "(shared/[^"]+)" import',data,re.M):
            if module not in shared:
                src.append((lead/module).read_text())
                shared.add(module)
        data=re.sub('^from "shared/.*','',data,flags=re.M)
        imports+=re.findall('^from .*',data,re.M)
        src.append(re.sub('^from .*','',data,flags=re.M))
    return '\n'.join(imports)+'\n\n'+'\n\n'.join(src)+'\n'
