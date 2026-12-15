from pathlib import Path
import shutil

def production(unit,build):
    source = Path(unit+'.lsrk').read_text()
    if unit in ('gate','corpus'):
        source+='\n'+Path('directory.lsrk').read_text()
    if unit=='corpus':
        shutil.copyfile('../vendor/base/text.lsrk',build/'text.lsrk')
        gate=Path('gate.lsrk').read_text()
        source=source.replace('import base_find','import base_find, base_compare')
        source+='\n'+gate[gate.index('fn dt_gate_less'):gate.index('fn dt_gate_length')]
    if unit=='record':
        for name in ['text.lsrk','radix.lsrk','fields.lsrk','number.lsrk','pull.lsrk','json.lsrk']:
            shutil.copyfile(Path('../vendor/base')/name,build/name)
    if unit=='batch':
        shutil.copyfile('../vendor/base/radix.lsrk',build/'radix.lsrk')
    if unit=='gate':
        for name in ['text.lsrk','digest.lsrk','codec.lsrk']:
            shutil.copyfile(Path('../vendor/base')/name,build/name)
    if unit in ('compare','property_corpus'):
        shutil.copyfile('../vendor/base/text.lsrk',build/'text.lsrk')
        if unit=='property_corpus': return source
        shutil.copyfile('../shared.lsrk',build/'shared.lsrk')
        prefix = ('from "text.lsrk" import base_validate, base_find, base_compare, base_scalar, base_whitespace\n'
                  'from "shared.lsrk" import DtFinding\n')
        return prefix+Path('../lead/census.lsrk').read_text()+'\n'+source
    return source
