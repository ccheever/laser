from pathlib import Path
import hashlib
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
        # Base exports the whole-message API. Join its private compression
        # and padding functions unchanged for the incremental gate.
        stream=Path('stream.lsrk').read_text()
        source=source.replace('import base_sha256','import base_sha256, dt_gate_sha')
        source+='\n'+stream.replace('from "digest.lsrk" import dt_gate_sha\n','')
        (build/'digest.lsrk').write_bytes(Path('../vendor/base/digest.lsrk').read_bytes()+b'\n'+Path('digest_piece.lsrk').read_bytes())
        source+='\n// digest.lsrk '+hashlib.sha256((build/'digest.lsrk').read_bytes()).hexdigest()+'\n'
        for name in ['text.lsrk','codec.lsrk']:
            shutil.copyfile(Path('../vendor/base')/name,build/name)
    if unit in ('compare','property_corpus'):
        shutil.copyfile('../vendor/base/text.lsrk',build/'text.lsrk')
        if unit=='property_corpus': return source
        shutil.copyfile('../shared.lsrk',build/'shared.lsrk')
        prefix = ('from "text.lsrk" import base_validate, base_find, base_compare, base_scalar, base_whitespace\n'
                  'from "shared.lsrk" import DtFinding\n')
        return prefix+Path('../lead/census.lsrk').read_text()+'\n'+source
    return source
