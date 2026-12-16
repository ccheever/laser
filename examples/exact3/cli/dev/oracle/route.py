import shutil


def stage(root,w,oracle):
    src=(root/'cli/src/ops/dev/server.rs').read_text()
    (w/'row.rs').write_text(src[src.index('#[derive(Clone, Debug, serde::Deserialize)]'):src.index('#[derive(Clone, Debug)]')])
    old=src[src.index('fn read_routes('):src.index('struct ConnectionGuard')]
    old+=src[src.index('impl RouteRow {'):src.index('fn read_confined_file(')]
    (w/'old_route.rs').write_text(old.replace('fn location(','fn orig_location('))
    shutil.copy(oracle/'adapter/route.rs',w/'ad_route.rs')
    shutil.copy(oracle/'route_cases.rs',w)


def compare(run,w,oracle):
    stage(run.tree,w,oracle)
    run.link(w/'route_cases.rs','route_cases','-L','.','-lstatic=manual',crates=['serde','tempfile','exact_location'])
    actual=run.run(w/'route_cases')
    assert actual==(oracle/'route.jsonl').read_text()
    return len(actual.splitlines())


def replay(oracle):
    import json,collections
    from replay import lit
    source=(oracle/'route_tests.lsrk').read_text()
    counts=collections.Counter()
    for tag,*args in map(json.loads,(oracle/'route.jsonl').read_text().splitlines()):
        name=f'test_xcli_route_{tag}_{counts[tag]}'
        counts[tag]+=1
        if tag=='rows':
            doc,rows=args
            data=bytearray([len(rows)])
            for row in rows:
                for j,v in enumerate(row):
                    if j==3:
                        data.extend((0 if v is None else v+1).to_bytes(4,'little'))
                    elif v is None:
                        data.append(255)
                    else:
                        data.append(len(v.encode()))
                        data.extend(v.encode())
            call=f'xdr_test_rows(src: {lit(doc)},want: {lit(data)})'
        elif tag=='path':
            patterns,path,expected=args
            lines=''.join(v+'\n' for v in patterns)
            call=f'xdr_test_match(patterns: {lit(lines)},path: {lit(path)},want: {expected})'
        else:
            pat,to,mapping,raw,alias,result=args
            call=f'xdr_test_redirect(alias: {str(alias).lower()},raw: {lit(raw)},pattern: {lit(pat)},target: {lit(to)},map: {lit(mapping)},want: {lit(result or "")},found: {str(result is not None).lower()})'
        source+=f'pub fn {name}() -> bool:\n\treturn {call}\n'
    return source


def mutations(run,batch,body,tests):
    seeds=[
        ('exact','4294967296+as_u64(i)','as_u64(i)','path_3'),
        ('candidate','if prior!=0: return as_u64(prior)','if prior!=0: return 0','path_7'),
        ('colon','if not colon: return 0','if colon: return 0','path_6'),
        ('capture','pattern[a]!=58','pattern[a]==58','path_6'),
        ('suffix','if as_u32(tail)!=as_u32','if as_u32(tail)==as_u32','path_7'),
        ('alias','if alias:', 'if not alias:', 'redirect_2'),
        ('mapping','if map[j]==61','if map[j]==58','redirect_3'),
        ('repeat','if other!=0 and loc_eq','if other==0 and loc_eq','redirect_213'),
        ('marker','or a[8]==0','or a[8]!=0','redirect_3'),
        ('url','name,b: b"url"','name,b: b"key"','rows_9'),
        ('map','if op==5:','if op==6:','rows_7'),
        ('tuple','op==1 and pos!=5','op==1 and pos!=4','rows_8'),
        ('status','st[5]<=65535','st[5]<65535','rows_11'),
        ('duplicate','i==0 and row[0]!=0','i==0 and row[0]==0','rows_9'),
        ('alias conflict','if i==0 and row[0]!=0: valid=false','if i==0 and row[0]!=0: valid=true','rows_10'),
        ('document','(row[1]!=0 or row[4]!=0)','(row[1]!=0 and row[4]!=0)','rows_9')]
    return batch.refuse(run,body,tests,['route','route_rows'],[(a,b,c,'route_'+d) for a,b,c,d in seeds],3,'dev')
