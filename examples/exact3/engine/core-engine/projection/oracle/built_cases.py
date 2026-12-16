"""Construct held and fresh keys, compare to the minimum tuple in Rust order."""
import random

def scenarios():
    rng=random.Random(34110)
    split=1<<63
    for n in range(14):
        starts=[0,0,5]
        held=[6,9,0,3]
        ids=[0,1,2,3,split+2,split+5,7]
        choices=[split,0,1,2,3]
        edits=[[1,1,5,0,0],[2,1,6,1,8],[8,split,10,1,2**64-1],[10,split,12,1,2**64-1]]
        old=[[1,1,1,1,0],[2,1,2,1,0],[3,1,3,1,1],[4,0,4,1,0],[5,split,5,1,4],[6,3,6,1,7]]
        if n:
            for row in edits+old:
                row[1]=rng.choice(choices)
            rng.shuffle(old)
        fresh=[8,n%3,4,10,0,n%6]
        live=[r for r in old if r[0] not in {x[0] for x in edits}]+edits
        locations={fresh[i]:(2*starts[fresh[i+1]],fresh[i+1],fresh[i+2]) for i in (0,3)}
        def place(row):
            node,_,_,_,p=row
            return locations.get(node,(0,0,p-3) if 6<=p<9 else (2*p+1,0,0))
        pairs=[]
        count=0
        for visit in ids:
            group=[r for r in live if r[3] and r[1]==(split if visit>=split else visit)]
            count+=len(group)
            row=min(group,key=place) if group else [0,0,0]
            pairs.extend([row[0],row[2]])
        yield starts,held,fresh,ids,sum(edits+old,[]),count,pairs

def cases(array,test):
    body=''
    for i,(a,h,f,v,r,count,pairs) in enumerate(scenarios()):
        setup=array('a',a)+array('h',h)+array('f',f)+array('v',v,'u64')+array('r',r,'u64')+array('b',[91]*len(pairs))
        call='ce_projection_bind_built(starts: a.as_slice(),held: h.as_slice(),fresh: f.as_slice(),visits: v.as_slice(),rows: r.as_slice(),changed: 4,edit bindings: b.as_mut_slice())'
        setup+='\tif '+call+'!='+str(count)+': return false\n'
        setup+=''.join(f'\tif b[{j}]!={x}: return false\n' for j,x in enumerate(pairs))
        if i==0:
            # An equal place keeps the old key first. Exercise empty
            # fresh and changed prefixes, all changed, and the last u32.
            narrow=call.replace('f.as_slice()','f.as_slice().take(0)').replace('h.as_slice()','h.as_slice().take(0)').replace('v.as_slice()','v.as_slice().take(1)').replace('r.as_slice()','short.as_slice()').replace('changed: 4','changed: 1')
            setup+=array('short',[1,0,7,1,4294967295, 2,0,8,1,4294967295],'u64')
            for count_changed,first in [(1,2),(0,1),(2,1)]:
                check=narrow.replace('changed: 1','changed: '+str(count_changed))
                setup+=f'\tif {check}!=2 or b[0]!={first}: return false\n'
            for var,n in [('f',5),('h',3),('r',49),('b',13)]:
                name=var+('.as_mut_slice()' if var=='b' else '.as_slice()')
                short=name+('.take_mut(' if var=='b' else '.take(')+str(n)+')'
                setup+='\tif '+call.replace(name,short)+'!=18446744073709551615: return false\n'
            setup+='\tif '+call.replace('changed: 4','changed: 11')+'!=18446744073709551615: return false\n'
            for name,new,old in [('f[1]',3,0),('h[2]',3,0),('r[9]',4294967296,8)]:
                setup+=f'\t{name}={new}\n\tif {call}!=18446744073709551615: return false\n\t{name}={old}\n'
        body+=test('built_'+str(i),setup+'\treturn true\n')
    return body
