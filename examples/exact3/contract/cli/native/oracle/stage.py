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
