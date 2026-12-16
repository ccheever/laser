"""Check window transfers and protocol decisions independently of the Rust shim."""
from replay import lit
def wide_tests():
    code=[]
    def case(name):
        code.append(f'''
pub fn test_wide_{name}() -> bool:
	var j: FixedArray[u64,9]=fixed_new()
	var d: FixedArray[u8,128]=fixed_new()
''')
    def check(s): code.append('\t'+s+'\n')
    def step(status,a='',b='',matched=False,only=True,infra=False,more=False,rows=1,names=2,n=5,width=2,size=4,extra=''):
        opts=','.join(f'{k}: {str(v).lower()}' for k,v in zip(
            ['only','matched','infra','more','rows','names','total','width','size'],
            [only,matched,infra,more,rows,names,n,width,size]))
        check(f'if at_seed_wide_apply({opts},a: {lit(a)}, b: {lit(b)},edit job: j.as_mut_slice(),edit dst: d.as_mut_slice())!= {status}: return false')
        if status>0: check(f'if j[0]!={status}: return false')
        if extra: check('if not ('+extra+'): return false')
    def end(s='true'): check('return '+s)
    case('unknown')
    step(1)
    step(6,extra='d.as_slice().eq_at(0,b"unknown W1 Apple Swift seed ") and j[8]==28')
    step(6,'ab\t',more=True,extra='j[8]==5 and j[6]==3 and j[7]==0')
    step(-2,'\x7f',extra='j[7]==1 and j[8]==7 and d.as_slice().eq_at(1,b"\\\\u{7f}\\"")')
    end()
    case('skips')
    step(1)
    step(2,matched=True)
    step(2,rows=2,extra='j[1]==1')
    step(3,matched=True,rows=2)
    step(0,rows=2)
    end()
    case('overlap')
    step(2,only=False)
    step(4,only=False,matched=True)
    step(4,'aaa','aa',extra='j[2]==2 and j[3]==1')
    step(7,'aaa','aa',extra='j[3]==2 and j[8]==18')
    step(8,extra='j[8]==9')
    step(10,extra='j[8]==0')
    step(9,'one',extra='j[5]==1 and j[8]==5')
    step(10,extra='j[8]==2')
    step(9,'',extra='j[5]==2 and j[8]==2')
    step(-2,extra='d.as_slice().eq_at(0,b"]) expected 1 anchor match, found 2") and j[8]==35')
    end()
    case('split')
    step(1)
    step(2,matched=True)
    step(3,matched=True)
    step(4,matched=True)
    step(4,'xab','abc',width=3,extra='j[2]==1 and j[3]==0')
    step(5,'abcd','abc',width=3,extra='j[2]==4 and j[4]==1 and j[6]==5 and j[3]==6')
    step(0,extra='j[6]==0')
    end()
    case('long')
    step(2,only=False)
    step(4,matched=True,infra=True)
    step(4,'xabc','ab',width=4,extra='j[2]==1')
    step(4,'abcd','ab',width=4,extra='j[6]==2')
    step(5,'cd','cd',width=4,extra='j[2]==5 and j[3]==5 and j[4]==1')
    step(0)
    end()
    case('empty')
    step(2,only=False)
    step(4,matched=True,infra=True)
    step(4,'é',n=3,width=0,extra='j[2]==2 and j[3]==2')
    step(7,'a',n=3,width=0,extra='j[3]==3')
    step(8)
    step(-2,names=0)
    end()
    case('boundary')
    check('j[0]=4')
    check('j[2]=4294967295')
    step(5,'abb','bb',n=4294967298,extra='j[4]==4294967296 and j[2]==4294967298 and j[3]==4294967300')
    end()
    case('malformed')
    check('j[0]=6')
    step(-1,b'\xff')
    step(-1,'\t'*64)
    end()
    return ''.join(code)+r'''
pub fn test_wide_utf8() -> bool:
	if at_seed_wide_text(b"abc",false)!=3: return false
	if at_seed_wide_text(b"abc\xf0",true)!=3: return false
	if at_seed_wide_text(b"abc\xf0",false)!= -6: return false
	if at_seed_wide_text(b"abc\xff",true)!= -6: return false
	return at_seed_wide_text(b"\xf0",true)== -6
'''
