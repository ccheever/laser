"""Stage the public modules and the transitive grammar declarations they use."""
from pathlib import Path
import re
import shutil

def stage(repo, work):
    cli=repo.parent
    for p in [cli/'shared.lsrk',cli/'paths/exports.lsrk',cli/'paths/workspace_policy.lsrk',
              *(cli/'vendor/base').glob('*.lsrk')]:
        shutil.copyfile(p,work/p.name)
    # The Lower group joins many unrelated declarations. Select whole
    # definitions from unmodified files to avoid its unrelated providers.
    grammar='from "text.lsrk" import base_validate\n'
    for file,names in [
        ('lower/bytes','CL_NONE cl_text'),
        ('syntax/shared','CS_NONE'),
        ('syntax/grammar_table','cs_matches cs_table_index'),
        ('lower/tables','CL_TAGS_SLOTS CL_TAGS_OFFSETS CL_TAGS_DATA'),
        ('lower/lookup','cl_tags_find cl_tags_tag'),
        ('lower/native','cl_is_module_tag'),
        ('lower/dataset','cl_dataset_is_word CL_DATASET_HOST_WORDS cl_dataset_under cl_dataset_reserved')]:
        source=(repo/'vendor'/(file+'.lsrk')).read_text()
        for name in names.split():
            declaration=re.search(r'^(?:pub )?(?:const|fn) '+name+r'\b.*(?:\n[ \t].*)*',source,re.M)
            assert declaration, name
            grammar+=declaration[0]+'\n\n'
    (work/'native_grammar.lsrk').write_text(grammar)

def words(data,literal):
    import json
    src='from "words.lsrk" import cli_native_words\n'
    for i,line in enumerate(data.splitlines()):
        mode,raw,p,answer=json.loads(line)
        src+=f'''pub fn test_cli_words_{i}() -> bool:
	var nodes: FixedArray[u32, 600]=fixed_new()
	var buf: FixedArray[u8, 192]=fixed_new()
	var rows: FixedArray[u32, 160]=fixed_new()
	var dst: FixedArray[u8, 384]=fixed_new()
	let n=cli_native_words(mode: {mode}, s: {literal(raw)}, platform: {literal(p)}, edit nodes: nodes.as_mut_slice(), edit buf: buf.as_mut_slice(), edit rows: rows.as_mut_slice(), edit dst: dst.as_mut_slice())
'''
        if 'Err' in answer:
            e=answer['Err']
            src+=f'\treturn n=={-10-len(e.encode())} and dst.as_slice().eq_at(0,{literal(e)})\n'
        else:
            src+=f"\tif n!={len(answer['Ok'])}: return false\n"
            for j,w in enumerate(answer['Ok']):
                if mode==4:
                    w,mask=w.split('=')
                    src+=f'\tif rows[{j*3+2}]!={mask}: return false\n'
                src+=f'\tif rows[{j*3+1}]!={len(w)} or not buf.as_slice().eq_at(rows[{j*3}],{literal(w)}): return false\n'
            src+='\treturn true\n'
    return src+(Path(__file__).parent/'words.in').read_text()

def slot(data,literal):
    import json
    src=(Path(__file__).parent/'slot.in').read_text()
    for i,line in enumerate(data.splitlines()):
        raw,code,file,cls,detail=json.loads(line)
        src+=f'\npub fn test_cli_slot_{i}() -> bool:\n\treturn cli_slot_compare(raw: {literal(raw)}, code: {code}, file: {literal(file)}, class_name: {literal(cls)}, detail: {literal(detail)})\n'
    return src

def packages(data,literal):
    import json
    src=(Path(__file__).parent/'packages.in').read_text()
    for i,line in enumerate(data.splitlines()):
        name,target,named,direct,docs,code,index,cls,ext,module=json.loads(line)
        raw=json.dumps(docs,separators=(',',':'),ensure_ascii=False)
        src+=f'\npub fn test_cli_binding_{i}() -> bool:\n\treturn cli_binding_case(name: {literal(name)},target: {literal(target)},raw: {literal(raw)},named: {str(named).lower()},direct: {direct},code: {code},index: {index},cls: {literal(cls)},ext: {literal(ext)},module_name: {literal(module)})\n'
    return src

def window_source(repo,work):
    from closure import closure
    vendor=repo/'vendor/analyze'
    files=[vendor/f for f in (vendor/'order').read_text().splitlines()]
    text,_=closure(files,['ca_shortcuts'])
    (work/'shortcut_analysis.lsrk').write_text('from "text.lsrk" import base_scalar, base_whitespace, base_compare\n'+text.replace('fn ca_shortcuts(', 'pub fn ca_shortcuts(')+'\n')
    for path in vendor.glob('*.rs'):
        shutil.copyfile(path,work/path.name)

def windows(data,literal):
    import json
    def blob(numbers):
        return 'b"'+''.join(f'\\x{i:02x}' for i in numbers)+'"'
    src='''from "shortcut_analysis.lsrk" import ca_shortcuts
from "exports.lsrk" import cli_manifest_decode, cli_manifest_member

fn cli_windows_case(raw: Slice[u8], crate_present: bool, x, expected: Slice[u8]) -> bool:
	var w: FixedArray[u32,8192]=fixed_new()
	var d: FixedArray[u8,8192]=fixed_new()
	var buf: FixedArray[u8,256]=fixed_new()
	var host=crate_present
	if raw.len>0:
		if cli_manifest_decode(s: raw, edit nodes: w.as_mut_slice(), edit buf: buf.as_mut_slice(), edit dst: d.as_mut_slice())<0: return false
		let obj=cli_manifest_member(nodes: w.as_slice(),buf: buf.as_slice(),obj: 0,key: b"host",flag: 0)
		host=cli_manifest_member(nodes: w.as_slice(),buf: buf.as_slice(),obj:,key: b"windows",flag: 0)!=4294967295
	if ca_shortcuts(x:,op: 14,edit w: w.as_mut_slice(),edit d: d.as_mut_slice())!=1 or d[0]!=1: return false
	if not host: return expected.len==0
	let n=ca_shortcuts(x:,op: 15,edit w: w.as_mut_slice(),edit d: d.as_mut_slice())
	return n==expected.len and d.as_slice().eq_at(0,expected)
'''
    for i,line in enumerate(data.splitlines()):
        manifest,crate,doc,output,count=json.loads(line)
        src+=f'\npub fn test_cli_windows_{i}() -> bool:\n\treturn cli_windows_case(raw: {literal(manifest)},crate_present: {str(crate).lower()},x: {blob(doc)},expected: {blob(output)})\n'
    return src

def command_source(repo,work):
    from closure import closure
    vendor=repo/'vendor/types'
    files=[vendor/f for f in (vendor/'order').read_text().splitlines()]
    text,_=closure(files,['ct_ck_default','ct_ck_size'])
    (work/'window_types.lsrk').write_text('from "text.lsrk" import base_compare\n'+text.replace('fn ct_ck_default(', 'pub fn ct_ck_default(').replace('fn ct_ck_size(', 'pub fn ct_ck_size(')+'\n')

def commands(data,literal):
    import json,re,struct
    src='from "window_types.lsrk" import ct_ck_size, ct_ck_default\n'
    ids={'type-exit-fullscreen':5,'type-window-opacity':6,'type-hide-window':7,'':0}
    for i,line in enumerate(data.splitlines()):
        text,key,message=json.loads(line)
        src+=f'\npub fn test_cli_commands_{i}() -> bool:\n\tvar dst: FixedArray[u8,512]=fixed_new()\n'
        calls=re.findall(r'^    (\w+)\((.*)\)$',text,re.M)
        assert calls
        for j,(cmd,arg) in enumerate(calls):
            p='p'+str(j)
            src+=f'\tvar {p}: FixedArray[u32,38]=fixed_new()\n'
            if arg:
                src+=f'\t{p}[0]=1\n'
                if arg=='n': src+=f'\t{p}[13]=3\n'
                elif arg.startswith('"'): src+=f'\t{p}[6]=1\n\t{p}[13]=4\n'
                else:
                    start=6
                    if arg.startswith('-'):
                        src+=f'\t{p}[6]=3\n\t{p}[11]=1\n'
                        start=22
                    lo,hi=struct.unpack('<II',struct.pack('<d',abs(float(arg))))
                    src+=f'\t{p}[{start}]=2\n\t{p}[{start+3}]={lo}\n\t{p}[{start+4}]={hi}\n'
            if cmd=='setWindowOpacity':
                call=f'ct_ck_size(p: {p}.as_slice(),b: b"",id: 6,edit dst: dst.as_mut_slice())'
            else:
                call=f'ct_ck_default(p: {p}.as_slice(),a: {literal(cmd)},edit dst: dst.as_mut_slice())'
            if key:
                src+=f'\tlet result={call}\n\treturn result=={(ids[key]<<32)+len(message.encode())} and dst.as_slice().eq_at(0,{literal(message)})\n'
                break
            src+=f'\tif {call}!=0: return false\n'
        if not key: src+='\treturn true\n'
    return src
