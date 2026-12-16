"""Use the published vocabulary and lowerer warning classifiers."""
import sys,hashlib
def stage(cli,work,commands,info,literal):
    assert len(commands)==3 and len(info)==1
    root=cli/'vocabulary'
    sys.path.insert(0,str(root/'oracle'))
    import command_replay,stage
    unit=stage.full(root,work,command_replay.order)
    answer=command_replay.tests(commands)
    foundation=cli/'vendor/contract/lower/foundation'
    library=''
    for module,function in [('warning_rank','pub fn cl_warning_rank_information(')]:
        src=(foundation/(module+'.lsrk')).read_text()
        i=src.index(function)
        library+=src[i:src.index('\n\n',i)]+'\n'
    _,name,expected=info[0].split('\t')
    assert expected in ['true','false']
    check=f'pub fn test_cli_information() -> bool:\n\treturn cl_warning_rank_information(id: {literal(name.encode())})=={expected}\n'
    (work/'vocab_test.lsrk').write_text(unit+'\n'+answer+'\n'+library.replace('\n  ','\n\t')+'\n'+check)
    (work/'commands.sha256').write_text(hashlib.sha256((answer+check).encode()).hexdigest()+'\n')
