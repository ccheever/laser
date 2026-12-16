"""Rebuild one group of K entry points against its committed vectors."""
from pathlib import Path as P
import re,subprocess,os,hashlib,sys
import dependencies,json
def closure(roots): return dependencies.closure(roots,check=False)
from cases import options,frames,style_cases,length_cases,projections,requests,families
root=P.cwd()
os.chdir(P(__file__).resolve().parents[1])
edit=os.environ['STYLE_EDIT']
text=next(P('vendor/base').glob('*/text.lsrk')).read_text()
def definition(code,name):
    return re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n+\t[^\n]*)*',code)[0]
def source(name):
    return re.sub('(?m)^from .*','',(root/name if (root/name).exists() else P(name)).read_text())
parts=[definition(text,name) for name in ['base_scalar','base_validate','base_find']]
parts.extend([source('escape.lsrk'),P('oracle/private.lsrk').read_text()])
types=P(os.environ['STYLE_TYPES']).read_text()
if edit=='option_color.lsrk':
    parts.extend([closure('plan_bytecode_instructions plan_reader_new'),source(edit),options()])
if edit=='keyframes.lsrk':
    parts.extend([definition(text,'base_compare'),definition(types,'WebSpan'),closure('motion_animations_parse'),source(edit),frames()])
if edit in ['registry.lsrk','layout.lsrk','styles.lsrk']:
    parts.extend([definition(types,'WebLayoutDefaults'),closure('motion_equal_ascii num_float'),source('registry.lsrk'),source('layout.lsrk'),source('styles.lsrk'),style_cases()])
if edit=='lengths.lsrk':
    parts.extend([definition(text,n) for n in ['base_emit','base_encode_scalar']])
    parts.extend([definition(types,'WebSpan'),closure('ks_region_from_name motion_equal_ascii'),
        source('registry.lsrk'),definition(source('layout.lsrk'),'web_styles_height'),source(edit),length_cases()])
if edit=='families.lsrk':
    parts.extend([definition(types,'WebLayoutDefaults'),closure('motion_equal_ascii num_float num_unsigned'),
        source('registry.lsrk'),source('layout.lsrk'),source('styles.lsrk'),source('projection.lsrk'),source(edit),families()])
if edit=='requests.lsrk':
    parts.extend([definition(types,'WebLayoutDefaults'),closure('motion_equal_ascii num_float num_unsigned'),
        source('registry.lsrk'),source('layout.lsrk'),source('styles.lsrk'),source('projection.lsrk'),source(edit),requests()])
if edit=='projection.lsrk':
    parts.extend([definition(types,'WebLayoutDefaults'),closure('motion_equal_ascii num_float num_unsigned'),
        source('registry.lsrk'),source('layout.lsrk'),source('styles.lsrk'),source(edit),projections()])
if edit=='validation.lsrk':
    parts.extend([closure('num_unsigned'),definition(source('projection.lsrk'),'web_styles_unsigned'),
        source('registry.lsrk'),source(edit),P('oracle/validation.lsrk').read_text()])
if sys.argv[1:]==["--fingerprint"]:
    chunks=["\n".join(parts).encode(),P("oracle/wasm.mjs").read_bytes(),P("oracle/vectors.jsonl").read_bytes()]
    print(hashlib.sha256(b"\0".join(chunks)).hexdigest())
    sys.exit(0)
path=root/'joined.lsrk'
path.write_text('\n'.join(parts))
binary=root/'mutated.wasm'
subprocess.run([os.environ['LASER'],'build',path,'--lean','--release','--target=wasm32','-o',binary],check=True)
result=json.loads(subprocess.check_output(['node','oracle/wasm.mjs',binary],timeout=20))
assert result['tests']>0 and result['calls']>0
