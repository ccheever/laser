def formatting(answers,lit):
    tests=['from "formatting.lsrk" import cli_format_source_at']
    for i,(canonical,id,parsed,uses,final,n,output) in enumerate(answers('formatting',('contract_syntax','serde_json'))):
        tests+=[f'pub fn test_cli_format_{i}() -> bool:', '  var members: FixedArray[u32,2]=fixed_new()']
        def check(stage,want,ok='true',error='',count=0):
            tests.append(f'  if cli_format_source_at(step: {stage}, canonical: {canonical}, ok: {ok}, id: {lit(error.encode())}, uses: {count}, members: members.as_slice())!={want}: return false')
        first=1 if canonical=='true' else 2
        check(0,first)
        scoped=final!=id and bool(id)
        unknown=id=='syntax-unknown-style'
        check(first,3 if unknown else 0,str(not id).lower(),id)
        if unknown:
            check(3,4 if scoped else 0,parsed,count=uses)
        if scoped:
            check(4,5)
            for _ in range(1 if final else 2):
                check(5,6)
                check(6,8 if final else (7 if int(n) else 9),str(not final).lower())
        tests.append('  return true')
    tests+=['pub fn test_cli_format_protocol() -> bool:', '  var members: FixedArray[u32,2]=fixed_new()']
    check(4,8,'false')
    check(3,0,'false',count=1)
    check(7,-2)
    check(1,0,'true','syntax-unknown-style')
    tests.append('  members[1]=1')
    check(3,4)
    tests+=['  return cli_format_source_at(step: 0, canonical: false, ok: true, id: b"\\xff", uses: 0, members: members.as_slice())==-2']
    return tests
