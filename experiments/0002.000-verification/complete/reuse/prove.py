#!/usr/bin/env python3
"""Source-bound real range consumer: direct encoder expansion vs call law reuse."""
from __future__ import annotations
import argparse
import copy
import gzip
import hashlib
import json
import resource
import sys
import time
from dataclasses import dataclass
from pathlib import Path

import z3

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from proofs import Checker, encoder, encoded_bytes, lex_lt, require_solver_version
from semantics import MAX_I64, MIN_I64, USIZE_MAX, WIDTH, conjunction, load_ir


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def structural_lemmas(checker):
    """Exact lex definition, arbitrary prefix/suffix, fixed nine-byte atom."""
    byte = z3.BitVecSort(8)
    prefix = z3.Array('arbitrary_prefix_bytes', z3.IntSort(), byte)
    suffix = z3.Array('arbitrary_suffix_bytes', z3.IntSort(), byte)
    a = [z3.BitVec('atom_a_' + str(i), 8) for i in range(9)]
    b = [z3.BitVec('atom_b_' + str(i), 8) for i in range(9)]
    p, s, i, j = z3.Ints('prefix_length suffix_length first_difference earlier_index')
    def digit(xs, k):
        result = xs[-1]
        for n in reversed(range(8)):
            result = z3.If(k == n, xs[n], result)
        return result
    def key_at(k):
        return z3.If(k < p, prefix[k], z3.If(k < p + 9, digit(a, k-p), suffix[k-p-9]))
    def bound_at(k):
        return z3.If(k < p, prefix[k], digit(b, k-p))
    def full_lt(left_len, right_len, left_at, right_at):
        earlier = z3.ForAll([j], z3.Implies(z3.And(j >= 0, j < i), left_at(j) == right_at(j)))
        mismatch = z3.Exists([i], z3.And(i >= 0, i < left_len, i < right_len, earlier,
                                        z3.ULT(left_at(i), right_at(i))))
        common = z3.ForAll([j], z3.Implies(z3.And(j >= 0, j < left_len), left_at(j) == right_at(j)))
        return z3.Or(mismatch, z3.And(left_len < right_len, common))
    fixed = z3.Or(*[z3.And(*[a[j] == b[j] for j in range(k)], z3.ULT(a[k], b[k])) for k in range(9)])
    theorem = full_lt(p+9+s, p+9, key_at, bound_at) == fixed
    checker.prove('structure.arbitrary-prefix-and-suffix', [p >= 0, s >= 0], theorem)
    def prefix_at(k): return prefix[k]
    def atom_at(k): return z3.If(k < p, prefix[k], digit(a, k-p))
    checker.prove('structure.prefix-shorter-than-atom', [p >= 0], full_lt(p,p+9,prefix_at,atom_at))
    def end_at(k): return z3.If(k < p, prefix[k], z3.BitVecVal(255,8))
    checker.prove('structure.atom-below-prefix-end', [p >= 0,a[0] == z3.BitVecVal(2,8)], full_lt(p+9,p+1,atom_at,end_at))
    # The loop is exact repeated push: after k iterations the old prefix plus
    # the first k suffix bytes, with sufficient mathematical usize capacity.
    k, length = z3.Ints('suffix_iteration appended_length')
    checker.prove('structure.suffix-loop-capacity', [p >= 0,s >= 0,p+9+s <= USIZE_MAX,k >= 0,k < s,length == p+9+k],
                  z3.And(length < USIZE_MAX,length+1 == p+9+(k+1)))
    checker.prove('structure.suffix-loop-termination', [k >= 0,k < s], z3.And(s-(k+1)>=0,s-(k+1)<s-k))
    old = z3.Array('loop_old_bytes',z3.IntSort(),byte)
    current = z3.Array('loop_current_bytes',z3.IntSort(),byte)
    index = z3.Int('loop_arbitrary_index')
    def invariant(contents, count):
        return z3.And(z3.ForAll([index],z3.Implies(z3.And(index>=0,index<p+9),contents[index]==old[index])),
            z3.ForAll([index],z3.Implies(z3.And(index>=0,index<count),contents[p+9+index]==suffix[index])))
    checker.prove('structure.suffix-loop-invariant-entry',[p>=0],invariant(old,0))
    updated=z3.Store(current,p+9+k,suffix[k])
    checker.prove('structure.suffix-loop-invariant-step',[p>=0,k>=0,k<s,invariant(current,k)],invariant(updated,k+1))
    combined=z3.If(index<p+9,old[index],suffix[index-p-9])
    checker.prove('structure.suffix-loop-exact-exit',[p>=0,s>=0,k==s,invariant(current,k),index>=0,index<p+9+s],current[index]==combined)
    return [q['name'] for q in checker.queries]


@dataclass(frozen=True)
class Bytes:
    parts: tuple


@dataclass(frozen=True)
class Integer:
    name: str


@dataclass
class State:
    env: dict
    path: object
    value: object = None
    returned: bool = False

    def fork(self, condition):
        return State(copy.copy(self.env), z3.simplify(z3.And(self.path, condition)))


def contains_bytes(value):
    return isinstance(value,Bytes) or isinstance(value,(tuple,list)) and any(contains_bytes(x) for x in value)


class Consumer:
    """Fail-closed interpreter of the bridge's typed AST and sequence pieces.

    Sequence comparisons are reduced only by the successful structural lemmas.
    No sample length or concrete prefix/suffix replaces the universal premise.
    """
    def __init__(self, ast, ir, route):
        if ast.get('schema') != 'laser-real-reuse-v1': raise ValueError('bad consumer schema')
        records=ast['functions']
        if len(records)!=2 or [f['name'] for f in records]!=['scan_range_gte_lt','scan_contains']:raise ValueError('exactly the two distinct ordered consumer functions required')
        self.functions = {f['name']: f for f in records}
        expected = {'scan_range_gte_lt': (['[]u8','i64','i64'],'Option<(List<u8>,List<u8>)>'),
                    'scan_contains': (['[]u8','i64','i64','i64','[]u8'],'bool')}
        for name,(params,ret) in expected.items():
            f=self.functions[name]
            if [p[1] for p in f['params']] != params or f['return'] != ret: raise ValueError('caller signature changed')
        self.ir,self.route=ir,route
        self.numbers={n:z3.BitVec('consumer_'+n,WIDTH) for n in ['low','high','number']}
        self.domain=conjunction(z3.And(n>=MIN_I64,n<=MAX_I64) for n in self.numbers.values())
        self.encoded={}
        self.laws=[]
        self.comparisons={}
        self.prefix_length,self.suffix_length=z3.Ints('consumer_prefix_length consumer_suffix_length')
        self.length_domain=z3.And(self.prefix_length>=0,self.suffix_length>=0,
                                   self.prefix_length+9+self.suffix_length<=USIZE_MAX)
    def bytes(self,name):
        if name not in self.encoded:
            self.encoded[name]=encoded_bytes(encoder(self.ir,self.numbers[name],prefix='direct_'+name))
        return self.encoded[name]
    def comparison(self,a,b):
        if self.route=='direct': return lex_lt(self.bytes(a),self.bytes(b))
        pair=(a,b)
        if pair not in self.comparisons:
            result=z3.Bool('call_order_'+a+'_'+b)
            self.comparisons[pair]=result
            self.laws.append(result==(self.numbers[a]<self.numbers[b]))
        return self.comparisons[pair]
    def less(self,left,right):
        if not isinstance(left,Bytes) or not isinstance(right,Bytes): raise ValueError('only byte sequence comparison supported')
        a,b=list(left.parts),list(right.parts)
        while a and b and a[0]==b[0]: a.pop(0);b.pop(0)
        if not a:
            lengths={'prefix':self.prefix_length,'suffix':self.suffix_length,'atom':9,'byte':1}
            return sum(lengths[part[0]] for part in b)>0
        if not b:return z3.BoolVal(False)
        if a[0][0]=='atom' and b[0]==('byte',255):
            if len(a)!=1 or len(b)!=1: raise ValueError('end-bound shape changed')
            # G01 establishes exact tag2 in both routes; the structural lemma then applies.
            return z3.BoolVal(True)
        if a[0][0]=='atom' and b[0][0]=='atom' and len(b)==1 and (len(a)==1 or a[1:]==[('suffix',)]):
            return self.comparison(a[0][1],b[0][1])
        raise ValueError('unsupported sequence comparison '+repr((a,b)))
    def call(self,name,args,state):
        f=self.functions[name]
        if len(args)!=len(f['params']):raise ValueError('caller arity changed')
        entered=State({p[0]:v for p,v in zip(f['params'],args)},state.path)
        return self.block(f['body'],[entered])
    def name(self,e):
        n=e['node']
        if n[0]!='name' or n[2] not in ['Param','Local']:raise ValueError('ordinary local place required')
        return n[1]
    def expression(self,e,state):
        n=e['node'];kind=n[0]
        if kind=='name':
            if n[2] in ['Local','Param']:
                if n[1] not in state.env:raise ValueError('unbound local')
                state.value=state.env[n[1]]
            elif n[1:] == ['None','Variant','None','Option']:state.value=('None',)
            else: state.value=('callable',*n[1:])
        elif kind in ['int','bool']:state.value=n[1]
        elif kind in ['tuple','list']:
            vals=[]
            for child in n[1:]:
                outcomes=self.expression(child,state)
                if len(outcomes)!=1:raise ValueError('branching literal unsupported')
                state=outcomes[0];vals.append(state.value)
            state.value=tuple(vals) if kind=='tuple' else vals
        elif kind=='not':
            state=self.one(n[1],state);state.value=z3.Not(state.value)
        elif kind=='binary':
            if n[1]=='&&':
                answer=[]
                for left_state in self.expression(n[2],state):
                    if left_state.returned:answer.append(left_state);continue
                    false_branch=left_state.fork(z3.Not(left_state.value))
                    if not z3.is_false(false_branch.path):false_branch.value=z3.BoolVal(False);answer.append(false_branch)
                    true_branch=left_state.fork(left_state.value)
                    if not z3.is_false(true_branch.path):answer.extend(self.expression(n[3],true_branch))
                return answer
            state=self.one(n[2],state);left=state.value;state=self.one(n[3],state);right=state.value
            state.value={'<':lambda:self.less(left,right),'>=':lambda:z3.Not(self.less(left,right))}[n[1]]()
        elif kind=='method':
            receiver=self.name(n[1]);state=self.one(n[1],state);value=state.value
            if n[2:4]==['to_list','view.to_list'] and not n[4] and isinstance(value,Bytes):state.value=Bytes(value.parts)
            elif n[2:4]==['push','list.push'] and len(n[4])==1 and isinstance(value,Bytes):
                state=self.one(n[4][0],state)
                if state.value!=255:raise ValueError('only exact end byte255 push supported outside suffix loop')
                state.env[receiver]=Bytes((*value.parts,('byte',255)));state.value=None
            else:raise ValueError('unsupported resolved primitive method')
        elif kind=='call':
            callee=n[1]['node']
            if callee[0]!='name':raise ValueError('direct resolved call required')
            vals=[]
            for arg in n[2]:state=self.one(arg,state);vals.append(state.value)
            if callee[1:]==['Value.Int','Variant','Int','Value'] and len(vals)==1 and isinstance(vals[0],Integer):state.value=('Int',vals[0])
            elif callee[1:]==['Some','Variant','Some','Option'] and len(vals)==1:state.value=('Some',vals[0])
            elif callee[1:]==['encode','Fn','encode','']:
                if len(vals)!=2 or not isinstance(vals[0],list) or len(vals[0])!=1 or vals[0][0][0]!='Int' or not isinstance(vals[1],Bytes):raise ValueError('only one exact integer encode call supported')
                out=self.name(n[2][1]);state.env[out]=Bytes((*vals[1].parts,('atom',vals[0][0][1].name)));state.value=None
            elif callee[2]=='Fn' and callee[1] in self.functions and callee[3]==callee[1] and callee[4]=='':
                nested=self.call(callee[1],vals,state)
                return [State(copy.copy(state.env),s.path,s.value) for s in nested]
            else:raise ValueError('unsupported resolved call '+repr(callee))
        elif kind=='block':return self.block(n[1],[state])
        elif kind=='if':
            state=self.one(n[1],state);condition=state.value;answer=[]
            for cond,body in [(condition,n[2]),(z3.Not(condition),None)]:
                branch=state.fork(cond)
                if z3.is_false(branch.path):continue
                if body is not None:answer.extend(self.block(body,[branch]))
                elif n[3] is None:branch.value=None;answer.append(branch)
                else:answer.extend(self.expression(n[3],branch))
            return answer
        elif kind=='match':
            arms=n[2]
            if len(arms)!=2 or sorted(p[1] for p,_ in arms if p and p[0]=='variant')!=['None','Some']:raise ValueError('exactly one Some and one None arm required')
            selected={}
            for pattern,body in arms:
                if pattern[1]=='None':
                    if pattern!=['variant','None']:raise ValueError('None requires a unit selector')
                else:
                    if len(pattern)!=3 or len(pattern[2])!=1:raise ValueError('Some requires one tuple payload')
                    payload=pattern[2][0]
                    if len(payload)!=3 or payload[0]!='tuple' or any(len(p)!=2 or p[0]!='bind' for p in payload[1:]) or payload[1][1]==payload[2][1]:raise ValueError('Some requires two distinct tuple bindings')
                selected[pattern[1]]=(pattern,body)
            state=self.one(n[1],state);value=state.value
            if not isinstance(value,tuple) or value[0] not in ['Some','None']:raise ValueError('only Option match supported')
            if contains_bytes(value):
                origin=self.name(n[1]);del state.env[origin]
            pattern,body=selected[value[0]]
            if value[0]=='Some':self.bind(pattern[2][0],value[1],state)
            return self.expression(body,state)
        elif kind=='for':
            state=self.one(n[2],state)
            if state.value!=Bytes((('suffix',),)) or n[1][0]!='bind':raise ValueError('only immutable arbitrary suffix loop supported')
            body=n[3]
            if len(body)!=1 or body[0][0]!='expr':raise ValueError('suffix loop body changed')
            push=body[0][1]['node']
            if push[0]!='method' or push[2:4]!=['push','list.push'] or len(push[4])!=1:raise ValueError('exact single suffix push required')
            pushed=push[4][0]['node']
            if pushed[0]!='name' or pushed[1]!=n[1][1] or pushed[2]!='Local':raise ValueError('loop must append exact current byte')
            receiver=self.name(push[1]);old=state.env[receiver]
            if not isinstance(old,Bytes):raise ValueError('suffix receiver is not bytes')
            state.env[receiver]=Bytes((*old.parts,('suffix',)));state.value=None
        elif kind=='return':
            raise ValueError('all explicit returns are outside the reuse fragment')
        else:raise ValueError('unsupported AST expression '+kind)
        return [state]
    def one(self,e,state):
        result=self.expression(e,state)
        if len(result)!=1:raise ValueError('unsupported nested branching expression')
        return result[0]
    def bind(self,pattern,value,state):
        if pattern[0]=='bind':state.env[pattern[1]]=value
        elif pattern[0]=='tuple' and isinstance(value,tuple) and len(value)==len(pattern)-1:
            for p,v in zip(pattern[1:],value):self.bind(p,v,state)
        else:raise ValueError('unsupported binding')
    def block(self,body,states):
        for stmt in body:
            next_=[]
            for state in states:
                if state.returned:next_.append(state);continue
                if stmt[0]=='let':
                    for out in self.expression(stmt[3],state):
                        if contains_bytes(out.value):
                            init=stmt[3]['node']
                            cloned=init[0]=='method' and init[2:4]==['to_list','view.to_list']
                            fresh_call=init[0]=='call' and init[1]['node'][1:]==['scan_range_gte_lt','Fn','scan_range_gte_lt','']
                            if not cloned and not fresh_call:raise ValueError('collection aliases through composite let initializers are outside the reuse fragment')
                        self.bind(stmt[2],out.value,out);next_.append(out)
                elif stmt[0]=='assign':
                    name=self.name(stmt[1]);state=self.one(stmt[2],state);value=state.value
                    if contains_bytes(value):
                        origin=self.name(stmt[2])
                        if origin!=name:del state.env[origin]
                    state.env[name]=value;state.value=None;next_.append(state)
                elif stmt[0]=='expr':next_.extend(self.expression(stmt[1],state))
                else:raise ValueError('unsupported AST statement')
            states=next_
        return states


def run(args):
    require_solver_version()
    ir=load_ir(args.ir);ast=json.loads(Path(args.consumer_ir).read_text())
    unsigned={k:v for k,v in ast.items() if k!='ir_sha256'}
    if ast.get('ir_sha256')!=hashlib.sha256(json.dumps(unsigned,sort_keys=True,separators=(',',':')).encode()).hexdigest():raise ValueError('consumer IR hash mismatch')
    if ast['source']['sha256']!=digest(args.source) or ast['codec_sha256']!=ir['source']['sha256'] or digest(args.codec)!=ir['source']['sha256']:raise ValueError('source/consumer/codec binding mismatch')
    library=json.loads(Path(args.library).read_text())
    if library.get('schema')!='laser-codec-complete-proof-report-v1' or library.get('ir_sha256')!=ir['ir_sha256']:raise ValueError('library report binding mismatch')
    required=['G01','G06']+(['G04'] if args.route=='reuse' else [])
    if library.get('status') is not None or library.get('solver')!={'name':'Z3','library':'4.15.3','package':'4.15.3.0'}:raise ValueError('unsupported library report or solver')
    dependencies=library.get('dependency_hashes')
    if not dependencies or any(digest(path)!=value for path,value in dependencies.items()):raise ValueError('library tool dependency binding mismatch')
    goals={g['goal']:g['status'] for g in library['goals']}
    queries={q['name']:q['status'] for q in library['queries']}
    if any(goals.get(g)!='proved' for g in required):raise ValueError('source-bound library dependency unproved')
    for goal in library['goals']:
        if goal['goal'] in required and (not goal.get('queries') or any(queries.get(q)!='proved' for q in goal['queries'])):raise ValueError('library query dependency missing or unproved')
    artifact=library.get('query_artifact',{})
    if not artifact.get('path') or digest(artifact['path'])!=artifact.get('sha256'):raise ValueError('library query artifact binding mismatch')
    checker=Checker(args.seed,args.timeout_ms)
    structural=structural_lemmas(checker)
    consumer=Consumer(ast,ir,args.route)
    state=State({},z3.BoolVal(True))
    prefix,suffix=Bytes((('prefix',),)),Bytes((('suffix',),))
    low,high,number=[Integer(n) for n in ['low','high','number']]
    interval=consumer.call('scan_range_gte_lt',[prefix,low,high],state)
    contains=consumer.call('scan_contains',[prefix,low,high,number,suffix],state)
    exists=z3.Or(*[s.path for s in interval if isinstance(s.value,tuple) and s.value[0]=='Some'])
    membership=z3.Or(*[z3.And(s.path,s.value) for s in contains])
    n=consumer.numbers
    premises=[consumer.domain,consumer.length_domain,*consumer.laws]
    checker.prove('consumer.interval-exists-iff',premises,exists==(n['low']<n['high']),structural)
    checker.prove('consumer.byte-membership-iff',premises,membership==z3.And(n['number']>=n['low'],n['number']<n['high']),structural)
    report={'schema':'laser-real-reuse-report-v1','route':args.route,'queries':checker.queries,
            'source':ast['source'],'codec_source':ir['source'],'ir_sha256':ir['ir_sha256'],
            'library_report_sha256':digest(args.library),'library_dependencies':required,
            'all_proved':all(q['status']=='proved' for q in checker.queries),
            'statement':'All i64 low/high/x, arbitrary finite byte prefix/suffix with prefix.len+9+suffix.len<=usize64_max: normal returned interval exists iff low<high; encoded key membership iff low<=x<high.',
            'assumptions':['same source codec/IR and exact successful library dependencies','64-bit host usize; successful host allocation/execution; no post-abort observation','immutable prefix/suffix views and unique mutable local lists; typed source calls','typed AST extraction, symbolic source interpreter, primitive list clone/push/iteration and first-difference lex semantics trusted'],
            'comparison_laws':len(consumer.laws),'direct_encoder_bundles':len(consumer.encoded),
            'contains_outcome_paths':len(contains),'interval_outcome_paths':len(interval)}
    return report


def main():
    p=argparse.ArgumentParser()
    for option in ['ir','consumer-ir','source','codec','library','output']:p.add_argument('--'+option,required=True)
    p.add_argument('--route',choices=['direct','reuse'],required=True);p.add_argument('--seed',type=int,default=17);p.add_argument('--timeout-ms',type=int,default=10000)
    args=p.parse_args();start,cpu=time.perf_counter(),time.process_time()
    try:report=run(args)
    except (ValueError,KeyError,TypeError,OSError,RuntimeError,z3.Z3Exception) as error:report={'schema':'laser-real-reuse-report-v1','route':args.route,'all_proved':False,'status':'binding-or-fragment-rejected','error':str(error),'queries':[]}
    queries={q['name']:q.pop('_smt2') for q in report['queries'] if '_smt2' in q}
    artifact=Path(args.output).with_suffix('.queries.json.gz');artifact.write_bytes(gzip.compress(json.dumps(queries,sort_keys=True).encode(),mtime=0))
    report.update(wall_seconds=time.perf_counter()-start,cpu_seconds=time.process_time()-cpu,peak_rss_bytes=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,query_artifact_sha256=digest(artifact))
    Path(args.output).write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps({k:report.get(k) for k in ['route','all_proved','status','error','wall_seconds']}))
    return 0 if report['all_proved'] else 2

if __name__=='__main__':raise SystemExit(main())
