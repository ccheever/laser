from group_runner import run, work, rust, oracle, evidence
import shutil,json

def answers(files,mode):
    for name in ('files.rs','files_driver.rs'):
        shutil.copyfile(oracle/name,work/name)
    shutil.copyfile(rust/'contract/cli/src/declaration/files.rs',work/'files_ref.rs')
    # Enable Rust's test-only opens field without compiling unrelated filesystem tests.
    body=(work/'files_ref.rs').read_text()
    (work/'files_vector.rs').write_text(body[:body.index('#[cfg(all(test, unix))]')])
    args=(work/'args').read_text().replace('answers.rs\n-o\nanswers\n','files_driver.rs\n-o\nfiles_driver\n')
    filesystem=next(p for p in files if p.name.startswith('libexact_filesystem'))
    (work/'files.args').write_text(args+'--cfg\ntest\n--extern\nexact_filesystem='+str(filesystem)+'\n')
    run(2,'compile_files',['rustc','@files.args'])
    log=run(2,'files',['./files_driver'])
    if mode!='harvest': assert log==(oracle/'files.tsv').read_text()
    evidence['rungs']['2'][-1]['vectors']=len(log.splitlines())

def replay(literal):
    code=(oracle/'files_test.in').read_text()
    msg,*cases=(oracle/'files.tsv').read_text().splitlines()
    for case in cases:
        fields=json.loads(case)
        if len(fields)==1:
            code+=f'\tif cli_capture_begin(edit rows:)!=0: return false\n\trows[2]={fields[0]}\n'
            continue
        key,reply,count,value,index=fields
        ok=str(reply is not None).lower()
        if index is None: index=4294967295
        code+=f'\tif not cli_pkg_turn(key: {literal(key)}, reply: {literal(reply or "")}, ok: {ok}, opens: {count}, id: {index}, expected: {literal(value or "")}, edit rows:, edit bytes:): return false\n'
    code+=f'\tlet n=cli_capture_refusal(edit dst: bytes.take_mut({len(msg)}))\n\treturn n=={len(msg)} and bytes.eq_at(0,{literal(msg)})\n'
    (work/'files_test.lsrk').write_text(code)
