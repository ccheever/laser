from pathlib import Path as P
import shutil
def join(d,code):
    # The lowerer itself joins these files. Select the complete helpers
    # and constants we use, excluding unrelated ABI entry points.
    source=P('relocation/vendor')
    shutil.copyfile(source/'base/cursor.lsrk',d/'cursor.lsrk')
    def read(path):return (source/(path+'.lsrk')).read_text()
    base=read('foundation/bytes')
    params=read('params/params')
    provider='\n'.join([base[base.index('const CL_NONE'):],params[:params.index('fn cl_params_file_hash')],
        params[params.index('fn cl_params_after'):params.index('@export_abi')],
        read('params/text').split('fn cl_params_ident')[0],
        read('design/packages').split('@export_abi\npub fn cl_theme_packages_namespace')[0]])
    provider='\n'.join('\t'*((len(l)-len(l.lstrip()))//2)+l.lstrip() for l in provider.splitlines())
    imports='from "cursor.lsrk" import base_append\nfrom "radix.lsrk" import base_padded\n'
    return imports+code+'\n'+provider.replace('@export_abi\n','').replace('pub fn cl_','fn cl_')+'\n'+P('relocation/relocate.lsrk').read_text()
