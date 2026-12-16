"""Stream selection, argument defaults, gallery identity and output lengths."""
from pathlib import Path
from verify_vectors import literal

def generate(g):
    tests=[Path(__file__).with_name('report.in').read_text()]
    def test(body):
        tests.append(f'pub fn test_cli_stream_{len(tests)}() -> bool:\n'+body+'\n')
    def route(reply,action,id=2,flag=0,row=0,written=0,refused=0,names=0,located=False,ok=True):
        test(f'\treturn cli_report_row(id: {id},reply: {reply},flags: {flag},entry: {row},written: {written},refused: {refused},names: {names},located: {str(located).lower()},ok: {str(ok).lower()})=={action}')
    for reply,action in [
        (0,290),(1,190),(3,206),(101,204),(136,205),(6,209),(106,203),(7,235),(107,234),
        (105,202),(111,212),(15,100),(23,100),(25,100),(17,100),(117,100),(118,202),
        (119,202),(19,101),(20,101),(21,107),(22,107),(126,223),(27,201),(28,201),
        (32,100),(33,100),(132,203),(133,203),(129,201),(130,201),(116,201),(121,201),
        (122,201),(123,201),(124,201)]:
        route(reply,action)
    route(3,211,flag=5)
    route(105,203,id=8)
    route(27,236,row=4)
    for reply in [10,11,12]:
        for row,flag,n,ok,action in [(0,2,1,False,101),(1,2,1,False,0),(7,0,0,True,110),
                   (7,0,1,True,0),(7,0,0,False,0),(1,0,2,True,208),(1,0,1,False,208)]:
            route(reply,action,flag=flag,row=row,written=n,ok=ok)
    for reply in [13,14,113,114]:
        route(reply,101)
        route(reply,201,row=1)
    for row,w,r,n,action in [(0,2,0,0,130),(2,1,1,0,131),(1,0,1,0,201),(3,0,0,0,132),
            (3,1,0,0,0),(3,1,0,1,133),(3,0,0,2,133),(3,0,1,2,0),(3,0,1,0,0)]:
        route(16,action,row=row,written=w,refused=r,names=n)
    for reply in [117,120]:
        route(reply,201,located=True,ok=False)
        route(reply,202,ok=False)
    for row,flag,action in [(0,10,100),(1,10,0),(2,10,0),(0,8,0),(2,8,113),(1,8,214)]:
        route(24,action,row=row,flag=flag)
    for row,action in [(0,0),(3,122),(5,120),(6,121)]:route(26,action,row=row)
    for i,name in [(2,'check'),(5,'symbols'),(12,'previews'),(13,'why'),(16,'types'),(17,'rust')]:
        expected=f'contract {name}: stdin: one\n' if i<16 else f'{name}: wrote one\n'
        test(f'\treturn cli_check_row(id: {i},action: {206 if i<16 else 209},expected: {literal(expected.encode())})')
    for action,s in [(100,'one'),(201,'one\n'),(203,'one: two\n'),(190,'usage: contract sources <file.contract>\n'),(290,'usage: contract sources <file.contract>\n')]:
        test(f'\treturn cli_check_row(id: 6,action: {action},expected: {literal(s.encode())})')
    for i,path,expected in [(2,'','app.contract'),(9,'a','program'),(14,'','app.contract'),(14,'d/','d/app.contract'),
                     (14,'日','日/app.contract'),(16,'a','a.d.ts'),(17,'file','file.d.ts')]:
        test(f'\treturn cli_check_default(id: {i},path: {literal(path.encode())},expected: {literal(expected.encode())})')
    for identities in [[],['a'],['a','b','a','a','b','c'],['','', 'ab','b','a','ab'],['日','β','日']]:
        data=bytearray()
        rows=[]
        for i,k in enumerate(identities):
            rows.extend([len(data),len(k.encode()),int(i%3==0)])
            data.extend(k.encode())
        body=f'\tvar rows: FixedArray[u32,{max(1,len(rows))}]=fixed_new()\n\tvar counts: FixedArray[u64,3]=fixed_new()\n'
        for i,v in enumerate(rows):body+=f'\trows[{i}]={v}\n'
        test(body+f'\tif not cli_report_gallery(text: {literal(bytes(data))},rows: rows.as_slice().take({len(rows)}),edit counts: counts.as_mut_slice()): return false\n\treturn counts[0]=={len(set(identities))} and counts[1]=={len(identities)} and counts[2]=={sum(rows[2::3])}')
    (g.work/'report_test.lsrk').write_text('\n'.join(tests))
