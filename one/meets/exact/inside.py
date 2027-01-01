"""What do two changes clash over, inside of one definition? Only files in which git conflicts. Reads merges.jsonl and defs.jsonl.*: inside.py REPOSITORY PART/PARTS"""
import json,sys,collections,glob,random,os
PART,PARTS=(int(x) for x in sys.argv[2].split('/')); sys.argv=[sys.argv[0],sys.argv[1],'merges.jsonl','x','0/1']
import importlib.util
spec=importlib.util.spec_from_file_location('defs',os.path.join(os.path.dirname(os.path.abspath(__file__)),'definitions.py')); D=importlib.util.module_from_spec(spec); spec.loader.exec_module(D)
import concurrent.futures as cf, re, difflib
R=[json.loads(l) for p in glob.glob('defs.jsonl.[0-9]') for l in open(p)]
byM={m['m']:m for m in map(json.loads,open('merges.jsonl'))}
jobs=[(r['m'],x['file']) for r in R for x in r['rows'] if x['git'] and x['defs']]
jobs=jobs[PART::PARTS]
SETS={'enum_variant_list':'a case of a sum','field_declaration_list':'a field of a record','match_block':'an arm of a match','array_expression':'an element of a list','use_list':'an import',
 'token_tree':'inside of a macro','arguments':'an argument of a call','parameters':'a parameter','field_initializer_list':'a field of a value','block':'a statement of a body','binary_expression':'a condition or sum',
 'let_chain':'a condition or sum','string_literal':'a text','string_content':'a text','raw_string_literal':'a text','line_comment':'a comment','block_comment':'a comment','struct_pattern':'a pattern','tuple_expression':'a tuple','or_pattern':'a pattern',
 'switch_statement':'an arm of a match','statements':'a statement of a body','code_block':'a statement of a body','array_literal':'an element of a list','statement_block':'a statement of a body','array':'an element of a list','object':'a field of a value','value_arguments':'an argument of a call',
 'function_item':'the head of a function','function_declaration':'the head of a function'}
def node_at(root,a,b):
    n=root
    while True:
        for c in n.children:
            if c.is_named and c.start_byte<=a and b<=c.end_byte and (c.start_byte<a or b<c.end_byte or a<b): n=c; break
        else: return n
def spans(src):
    out=[];p=0
    for m in D.TOK.finditer(src):
        if not m.group().isspace(): out.append((m.group(),m.start(),m.end()))
    return out
def one(j):
    m,f=j; M=byM[m]; ext=os.path.splitext(f)[1]; b=D.git('merge-base',M['a'],M['b']).strip()
    T=[D.tree(c,[f]).get(f) for c in (b,M['a'],M['b'])]
    if not all(T): return []
    B,O,Th=(D.defs(t,ext) for t in T); res=[]
    for k in B:
        if k in O and k in Th and D.squeeze(B[k])!=D.squeeze(O[k])!=D.squeeze(Th[k])!=D.squeeze(B[k]):
            LB,LO,LT=(x.split(b'\n') for x in (B[k],O[k],Th[k]))
            E=lambda y:[(i1,i2,j1,j2) for tag,i1,i2,j1,j2 in difflib.SequenceMatcher(None,LB,y,autojunk=False).get_opcodes() if tag!='equal']
            off=[0]
            for l in LB: off.append(off[-1]+len(l)+1)
            root=None
            for x in E(LO):
                for y in E(LT):
                    if not(x[0]<=y[1] and y[0]<=x[1]): continue
                    ro,rt=LO[x[2]:x[3]],LT[y[2]:y[3]]
                    if x[:2]==y[:2] and ro==rt: continue
                    a,z=min(x[0],y[0]),max(x[1],y[1])
                    bb=b'\n'.join(LB[a:z]); oo=b'\n'.join(LB[a:x[0]]+ro+LB[x[1]:z]); tt=b'\n'.join(LB[a:y[0]]+rt+LB[y[1]:z])
                    tb,to,t2=[v[0] for v in spans(bb)],[v[0] for v in spans(oo)],[v[0] for v in spans(tt)]
                    if root is None: root=D.parser(ext).parse(B[k]).root_node
                    pa=off[a]+(len(LB[a])-len(LB[a].lstrip()) if a<len(LB) and z>a else 0); pz=off[z]-1 if z>a else pa
                    n=node_at(root,min(pa,len(B[k])),min(max(pz,pa),len(B[k])))
                    while n is not None and n.type not in SETS: n=n.parent
                    where=SETS.get(n.type,'?') if n is not None else 'top'
                    if max(len(tb),len(to),len(t2))>2500: how='both rewrite a long piece'
                    else:
                        F=lambda v:[(i1,i2,tuple(v[j1:j2])) for tag,i1,i2,j1,j2 in difflib.SequenceMatcher(None,tb,v,autojunk=False).get_opcodes() if tag!='equal']
                        ex,ey=F(to),F(t2); cl=[(p,q) for p in ex for q in ey if p!=q and p[0]<=q[1] and q[0]<=p[1]]
                        if not cl: how='different tokens of the same or the next line'
                        elif all(p[0]==p[1] and q[0]==q[1] for p,q in cl): how='both insert at one place'
                        elif all((p[0]==p[1])!=(q[0]==q[1]) or p[1]==q[0] or q[1]==p[0] for p,q in cl): how='one inserts beside or inside what the other changes'
                        else: how='both change the same tokens'
                    res.append((how,where,(b' '.join(ro)[:140].decode('utf8','replace'),b' '.join(rt)[:140].decode('utf8','replace')),f,k))
    return res
with cf.ThreadPoolExecutor(3) as ex: Z=[z for r in ex.map(one,jobs) for z in r]
json.dump(Z,open(f'clash.{PART}.json','w'))
