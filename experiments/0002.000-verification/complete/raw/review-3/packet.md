You are one independent reviewer. No tools, spawning, clones or remote commands. One bounded final delta review, same immutable codec bridge/semantics/proofs as review-1/packet.md; current changed sources supplied in full. Review current consumer translation/proofs and runner for MATERIAL false-positive or evidence-classification defects. The consumer is an experimental port of real Snapback scan_range integer gte/lt behavior, on arbitrary encoded prefix and arbitrary suffix, not a production migration. Direct expands exact encoder order terms; reuse uses successfully proved source-bound G04; both use G01/G06, same prefix/suffix lemmas, same domain, same claims. Current source admits no explicit Return anywhere (tail expressions supported); rejects every duplicate/shadow binder across function params/locals/patterns/loops/matches; conservatively rejects collection aliases, consumes moves; && path-splits and does not run skipped RHS; empty suffix comparison uses symbolic length. Tests deliberately seed previously possible shadow/shortcircuit/nestedreturn/empty-suffix mistakes. Author chose narrower admission instead of implementing arbitrary abrupt control flow. Baseline and3benign consumer edits (rename, independent-bound reorder, reverse final condition) plus2codec edits must retain goals; valid explicit early-return edit is now unsupported and must not be reported proved. Runtime contradiction controls must be actual Pilot failures; unsupported benign edits explicitly separate. Main runner covers1352cases peracceptedvariant, G01-G07+8nonvacuity cases; unknown is never proof. Multiplier255 can timeout; runner requires notproved + actual Pilotdifference and labels it accordingly. Root manifest scopes only used core/bridge/oracle deps, independent reuse matrix owns its own deps. Remaining trust: parser/typechecker/translation, Python model, stated primitive/lexical/loop proof rules, Pilot correspondence, Z3UNSAT; no independentkernelcertificate claimed. Current complete branch proofs7/7havepassed and actualPilotconformance matched; final reruns in progress. Review logically, not assuming test pass establishes soundness. Begin final answer VERDICT: READY or VERDICT: CHANGES and concise concrete material findings/minimal fixes. No progress-only response. No other reviewer's output included.

--- FILE experiments/0002.000-verification/complete/reuse/prove.py SHA256 851c2369f2c7672619262a0db7d2e98fde794cf210f0840da45776a89ed66dd2 ---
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
        self.functions = {f['name']: f for f in ast['functions']}
        if set(self.functions) != {'scan_range_gte_lt','scan_contains'}: raise ValueError('function set changed')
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
            state=self.one(n[1],state);value=state.value
            if not isinstance(value,tuple) or value[0] not in ['Some','None']:raise ValueError('only Option match supported')
            if contains_bytes(value):
                origin=self.name(n[1]);del state.env[origin]
            selected=[]
            for pattern,body in n[2]:
                if pattern[0]!='variant' or pattern[1] not in ['Some','None']:raise ValueError('Option patterns required')
                if pattern[1]!=value[0]:continue
                if value[0]=='Some':
                    if len(pattern)!=3 or len(pattern[2])!=1:raise ValueError('Some tuple pattern required')
                    self.bind(pattern[2][0],value[1],state)
                selected.extend(self.expression(body,state))
            if not selected:raise ValueError('missing Option case')
            return selected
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


--- FILE experiments/0002.000-verification/complete/reuse/run.py SHA256 1a686bebd97b54046ca043c0750beb98f96d4eae27043480391ae4c6c4a2e636 ---
#!/usr/bin/env python3
"""Measure the real scan consumer's complete observable maintenance pipeline."""
from __future__ import annotations
import argparse
import hashlib
import json
import platform
import re
import resource
import statistics
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

HERE=Path(__file__).resolve().parent
COMPLETE=HERE.parent
EXPERIMENT=COMPLETE.parent
ROOT=EXPERIMENT.parents[1]


def digest(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def hashes(paths):return {str(p.resolve()):digest(p) for p in sorted(set(paths)) if p.is_file()}
def canonical(value):return hashlib.sha256(json.dumps(value,sort_keys=True,separators=(',',':')).encode()).hexdigest()


class Runner:
    def __init__(self,out):self.out=out;self.runs=[]
    def invoke(self,command,label,timeout=60):
        start,cpu=time.perf_counter(),resource.getrusage(resource.RUSAGE_CHILDREN)
        process=subprocess.Popen([str(x) for x in command],cwd=ROOT,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        try:stdout,stderr=process.communicate(timeout=timeout);code=process.returncode
        except subprocess.TimeoutExpired:process.kill();stdout,stderr=process.communicate();code=124;stderr+='\nTIMEOUT\n'
        after=resource.getrusage(resource.RUSAGE_CHILDREN)
        (self.out/(label+'.stdout')).write_text(stdout);(self.out/(label+'.stderr')).write_text(stderr)
        result={'command':[str(x) for x in command],'pid':process.pid,'label':label,'exit':code,'wall_seconds':time.perf_counter()-start,
                'cpu_seconds':after.ru_utime+after.ru_stime-cpu.ru_utime-cpu.ru_stime,'children_maxrss_highwater':after.ru_maxrss}
        self.runs.append(result)
        print(json.dumps({'command':label,'exit':code,'seconds':result['wall_seconds']}),flush=True)
        return result,stdout
    def require(self,command,label):
        result,stdout=self.invoke(command,label)
        if result['exit']:raise RuntimeError(label+' failed')
        return result,stdout


def generate_tests(rows):
    if len(rows)!=108:raise ValueError('fixture census must be exactly108, no empty/vacuous fixtures')
    seq=lambda xs:'['+', '.join(map(str,xs))+']'
    lines=['#[profile(systems)]','test "real Snapback scan range integer port matches original application source fixtures" {']
    for r in rows:
        args=', '.join([seq(r['prefix']),str(r['low']),str(r['high'])])
        interval='None' if r['interval'] is None else 'Some(('+seq(r['interval'][0])+', '+seq(r['interval'][1])+'))'
        lines.append(f'  assert scan_range_gte_lt({args}) == {interval}')
        lines.append('  assert scan_contains('+args+', '+str(r['number'])+', '+seq(r['suffix'])+') == '+str(r['contains']).lower())
    return '\n'.join([*lines,'}'])+'\n'


def extract_consumer(runner,bridge,package,label):
    result,stdout=runner.invoke([bridge,package/'codec.lsr',package/'scan.lsr'],label)
    if result['exit']:return result,None
    ast=json.loads(stdout)
    ast['source']={'path':str((package/'scan.lsr').resolve()),'sha256':digest(package/'scan.lsr')}
    ast['codec_sha256']=digest(package/'codec.lsr')
    ast['ir_sha256']=canonical(ast)
    path=runner.out/(label+'.ir.json');path.write_text(json.dumps(ast,indent=2)+'\n')
    return result,path


def read_fresh(path,run):
    if run['exit'] or not path.is_file():return {'all_proved':False,'status':'failed-process'}
    try:return json.loads(path.read_text())
    except (OSError,ValueError):return {'all_proved':False,'status':'malformed-report'}


def variant_sources(original):
    lower='''  let mut lower = prefix.to_list()
  encode([Value.Int(low)], lower)
  if lo < lower {
    lo = lower
  }
'''
    upper='''  let mut upper = prefix.to_list()
  encode([Value.Int(high)], upper)
  if upper < hi {
    hi = upper
  }
'''
    if lower+upper not in original:raise ValueError('baseline consumer shape changed')
    rename=original
    for a,b in [('low','lower_limit'),('high','upper_limit'),('lo','start'),('hi','stop'),('key','encoded_key')]:rename=re.sub(r'\b'+a+r'\b',b,rename)
    early=original.replace('''  if lo < hi {
    Some((lo, hi))
  } else {
    None
  }
''','''  if lo >= hi {
    return None
  }
  Some((lo, hi))
''')
    return {'baseline':original,'rename':rename,'reorder-independent-bounds':original.replace(lower+upper,upper+lower),'reverse-empty-condition':original.replace('''  if lo < hi {
    Some((lo, hi))
  } else {
    None
  }
''','''  if !(lo < hi) {
    None
  } else {
    Some((lo, hi))
  }
'''),'unsupported-early-return':early,
            'wrong-upper-value':original.replace('encode([Value.Int(high)], upper)','encode([Value.Int(low)], upper)'),
            'wrong-lower-max':original.replace('if lo < lower','if lower < lo'),
            'unsupported-suffix-effect':original.replace('key.push(byte)','key.push(255)'),
            'unsupported-extra-effect':original.replace('hi.push(255)','hi.push(255)\n  lo.push(0)'),
            'wrong-shadowed-lower':original.replace('  if lo < lower {\n    lo = lower','  if lo < lower {\n    let mut lo = prefix.to_list()\n    lo = lower'),
            'wrong-empty-suffix-condition':original.replace('  match range {','  let prefix_guard = prefix.to_list()\n  let mut suffix_guard = prefix.to_list()\n  for guard_byte in suffix {\n    suffix_guard.push(guard_byte)\n  }\n  match range {').replace('!(key < lo) && key < hi','!(key < lo) && key < hi && prefix_guard < suffix_guard'),
            'wrong-short-circuit-write':original.replace('    lo = lower','    let ignored = false && {\n      lo = lower\n      true\n    }'),
            'wrong-nested-return-operand':original.replace('!(key < lo) && key < hi','!(key < lo) && !{ return !(key < hi) }'),
            'unsupported-composite-collections':original.replace('  hi.push(255)','  hi.push(255)\n  let (saved_lo, saved_hi) = (prefix.to_list(), prefix.to_list())')}



def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args()
    out=args.output.resolve()
    if out.exists() and any(out.iterdir()):p.error('output must be fresh or empty')
    out.mkdir(parents=True,exist_ok=True);runner=Runner(out)
    started=time.perf_counter();start_utc=datetime.now(timezone.utc).isoformat()
    report={'schema':'laser-real-reuse-cost-v1','start_utc':start_utc,'platform':platform.platform(),'python':sys.version,
            'runs':runner.runs,'trials':[],'controls':{},'unmeasured':['human hours','per-route authoring effort','per-route model calls/tokens','hardware-cold filesystem state'],
            'timing_labels':'fresh-build means a new target directory; fresh-process means Python restarted; warm means same machine and build artifacts, not a persistent solver',
            'cost_scope':'automated wall/CPU/RSS/logs, fresh build, type/Pilot checks, actual-source fixtures, extraction, full library proving, caller proving, controls; engineering/review labor reported separately'}
    input_paths=[*HERE.glob('*.py'),*HERE.glob('*.rs'),*HERE.glob('*.json'),*HERE.glob('*.jsonl'),*HERE.glob('bridge/src/*.rs'),HERE/'bridge/Cargo.toml',HERE/'bridge/Cargo.lock',*HERE.glob('consumer/*'),
                 COMPLETE/'proofs.py',COMPLETE/'semantics.py',EXPERIMENT/'bridge/extract.py',*list((EXPERIMENT/'bridge/src').glob('*.rs')),
                 *list((ROOT/'crates').glob('*/src/**/*.rs')),*list((ROOT/'crates').glob('*/Cargo.toml')),ROOT/'std/prelude.lsr',ROOT/'target/debug/laser',ROOT/'Cargo.toml',ROOT/'Cargo.lock']
    report['inputs_before']=hashes(input_paths)
    try:
        runner.require(['cargo','build','--manifest-path',EXPERIMENT/'bridge/Cargo.toml'],'setup-complete-bridge-warm-build')
        fresh_target=out/'fresh-build/target'
        build,unused=runner.require(['cargo','build','--manifest-path',HERE/'bridge/Cargo.toml','--target-dir',fresh_target],'setup-reuse-bridge-fresh-build')
        bridge=fresh_target/'debug/reuse-bridge'
        runner.require(['cargo','build','--manifest-path',HERE/'bridge/Cargo.toml','--target-dir',fresh_target],'setup-reuse-bridge-warm-build')
        provenance=json.loads((HERE/'provenance.json').read_text())
        if digest(HERE/'upstream_key.rs')!=provenance['source']['snapback4/crates/snapback4-core/src/key.rs'] or digest(HERE/'upstream_scan_range.rs')!=provenance['scan_range_slice']['sha256']:raise ValueError('frozen upstream source hashes changed')
        native=fresh_target/'upstream-fixture'
        runner.require(['rustc','--edition=2024',HERE/'upstream_fixture.rs','-o',native],'setup-original-application-compile')
        fixture_run,fixture_text=runner.require([native],'setup-original-application-fixtures')
        if fixture_text!=(HERE/'fixtures.jsonl').read_text():raise ValueError('original application output differs from committed fixtures')
        rows=[json.loads(line) for line in fixture_text.splitlines()];tests=generate_tests(rows)
        report['fixture_cases']=len(rows);report['fixture_sha256']=digest(HERE/'fixtures.jsonl')
        scan=(HERE/'consumer/scan.lsr').read_text();codec=(ROOT/'examples/key_encoder/codec.lsr').read_text()
        sources=variant_sources(scan);libraries={}
        cases=[('baseline',17),('baseline',29),('baseline',43),('rename',17),('reorder-independent-bounds',17),('reverse-empty-condition',17),('codec-rename',17),('codec-reassociate',17)]
        # Alternate route order; baseline seeds precede edits so the shared setup
        # and exact library reuse are visible, not charged invisibly to reuse.
        for index,(name,seed) in enumerate(cases):
            label=name+'-'+str(seed);package=out/label;package.mkdir()
            source=sources.get(name,scan)
            code=codec
            if name=='codec-rename':code=re.sub(r'\bshift\b','shift_bits',codec)
            if name=='codec-reassociate':code=codec.replace('((7 - i) * 8)','(56 - i * 8)')
            (package/'codec.lsr').write_text(code);(package/'scan.lsr').write_text(source);(package/'tests.lsr').write_text(tests);(package/'package.json').write_bytes((HERE/'consumer/package.json').read_bytes())
            check,_=runner.require([ROOT/'target/debug/laser','check',package],label+'-type-check')
            pilot,_=runner.require([ROOT/'target/debug/laser','test',package],label+'-pilot-fixtures')
            extraction,consumer_ir=extract_consumer(runner,bridge,package,label+'-consumer-extract')
            if consumer_ir is None:raise RuntimeError('consumer extraction failed')
            code_hash=digest(package/'codec.lsr')
            fresh_library=code_hash not in libraries
            if fresh_library:
                extraction_run,ir_text=runner.require([sys.executable,EXPERIMENT/'bridge/extract.py','--complete',package/'codec.lsr'],label+'-library-extract')
                ir_path=out/(label+'-library.ir.json');ir_path.write_text(ir_text)
                library_path=out/(label+'-library.json')
                library_run,_=runner.require([sys.executable,COMPLETE/'proofs.py','--ir',ir_path,'--output',library_path,'--seed',seed,'--timeout-ms','10000'],label+'-library-prove')
                library=read_fresh(library_path,library_run)
                if len(library.get('goals',[]))!=7 or any(g['status']!='proved' for g in library['goals']):raise RuntimeError('complete library is not proved')
                library['dependency_hashes']=hashes([COMPLETE/'proofs.py',COMPLETE/'semantics.py',EXPERIMENT/'bridge/extract.py',
                    *list((EXPERIMENT/'bridge/src').glob('*.rs')),*list((ROOT/'crates').glob('*/src/**/*.rs')),
                    *list((ROOT/'crates').glob('*/Cargo.toml')),EXPERIMENT/'bridge/Cargo.toml',EXPERIMENT/'bridge/Cargo.lock',
                    EXPERIMENT/'bridge/target/debug/codec-bridge',ROOT/'Cargo.toml',ROOT/'Cargo.lock',ROOT/'std/prelude.lsr'])
                library_path.write_text(json.dumps(library,indent=2)+'\n')
                libraries[code_hash]=(ir_path,library_path)
            ir_path,library_path=libraries[code_hash]
            trial={'name':name,'seed':seed,'library_cache_hit':not fresh_library,'shared_caller_maintenance_seconds':check['wall_seconds']+pilot['wall_seconds']+extraction['wall_seconds'],
                   'source_sha256':digest(package/'scan.lsr'),'codec_sha256':code_hash,'routes':{}}
            for route in (['direct','reuse'] if index%2==0 else ['reuse','direct']):
                proof_path=out/(label+'-'+route+'.json')
                invocation,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',consumer_ir,'--source',package/'scan.lsr','--codec',package/'codec.lsr','--library',library_path,'--route',route,'--seed',seed,'--output',proof_path],label+'-'+route)
                result=read_fresh(proof_path,invocation)
                trial['routes'][route]={'process':invocation,'all_proved':result.get('all_proved',False),'proof_wall_seconds':result.get('wall_seconds'),'caller_query_seconds':sum(q['wall_seconds'] for q in result.get('queries',[]) if q['name'].startswith('consumer.')),
                                        'query_bytes':sum(q.get('smt2_bytes',0) for q in result.get('queries',[]))}
            report['trials'].append(trial)
        baseline_package=out/'baseline-17';ir_path,library_path=libraries[digest(baseline_package/'codec.lsr')]
        for name in ['wrong-upper-value','wrong-lower-max','wrong-shadowed-lower','wrong-empty-suffix-condition','wrong-short-circuit-write','wrong-nested-return-operand','unsupported-early-return','unsupported-composite-collections','unsupported-suffix-effect','unsupported-extra-effect']:
            package=out/name;package.mkdir()
            for file in ['codec.lsr','tests.lsr','package.json']:(package/file).write_bytes((baseline_package/file).read_bytes())
            (package/'scan.lsr').write_text(sources[name])
            pilot,_=runner.invoke([ROOT/'target/debug/laser','test',package],name+'-pilot')
            extracted,consumer_ir=extract_consumer(runner,bridge,package,name+'-extract')
            control={'pilot_detected':pilot['exit']!=0,'extraction_exit':extracted['exit'],'routes':{}}
            if consumer_ir:
                for route in ['direct','reuse']:
                    output=out/(name+'-'+route+'.json')
                    invocation,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',consumer_ir,'--source',package/'scan.lsr','--codec',package/'codec.lsr','--library',library_path,'--route',route,'--output',output],name+'-'+route)
                    result=json.loads(output.read_text()) if output.is_file() else {}
                    control['routes'][route]={'exit':invocation['exit'],'all_proved':result.get('all_proved',False),'status':result.get('status'),'queries':{q['name']:q['status'] for q in result.get('queries',[])}}
            control['classification']='semantic defect' if name.startswith('wrong-') else 'unsupported edit; fixtures may preserve claimed behavior'
            proof_rejected=extracted['exit']!=0 or bool(control['routes']) and all(not v['all_proved'] for v in control['routes'].values())
            control['detected']=proof_rejected and (control['pilot_detected'] if name.startswith('wrong-') else True)
            report['controls'][name]=control
        # Copying a prior AST onto a changed consumer must fail before proving.
        _,baseline_ir=extract_consumer(runner,bridge,baseline_package,'stale-consumer-original-extract')
        stale_output=out/'stale-consumer.json'
        stale,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',baseline_ir,'--source',out/'wrong-upper-value/scan.lsr','--codec',baseline_package/'codec.lsr','--library',library_path,'--route','reuse','--output',stale_output],'stale-consumer-reject')
        stale_report=json.loads(stale_output.read_text())
        report['controls']['stale-consumer']={'detected':stale['exit']!=0 and not stale_report['all_proved'],'status':stale_report.get('status')}
        # Evidence validation controls do not alter the actual frozen tools.
        baseline_library=json.loads(library_path.read_text())
        faulty={}
        stale_tool=json.loads(json.dumps(baseline_library));first=next(iter(stale_tool['dependency_hashes']));stale_tool['dependency_hashes'][first]='0'*64;faulty['stale-library-tool-manifest']=stale_tool
        missing=json.loads(json.dumps(baseline_library));missing['queries']=[q for q in missing['queries'] if q['name']!='G04.order-iff'];faulty['missing-library-order-query']=missing
        artifact=json.loads(json.dumps(baseline_library));artifact['query_artifact']['sha256']='0'*64;faulty['stale-library-query-artifact']=artifact
        for name,broken in faulty.items():
            broken_path=out/(name+'-input.json');broken_path.write_text(json.dumps(broken,indent=2)+'\n');result_path=out/(name+'.json')
            command,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',ir_path,'--consumer-ir',baseline_ir,'--source',baseline_package/'scan.lsr','--codec',baseline_package/'codec.lsr','--library',broken_path,'--route','reuse','--output',result_path],name)
            result=json.loads(result_path.read_text()) if result_path.is_file() else {}
            report['controls'][name]={'detected':command['exit']!=0 and not result.get('all_proved',False),'status':result.get('status'),'error':result.get('error')}
        renamed=out/'codec-rename-17';renamed_ir,renamed_library=libraries[digest(renamed/'codec.lsr')]
        _,renamed_consumer=extract_consumer(runner,bridge,renamed,'stale-library-new-source-extract');stale_library_output=out/'stale-library-source.json'
        command,_=runner.invoke([sys.executable,HERE/'prove.py','--ir',renamed_ir,'--consumer-ir',renamed_consumer,'--source',renamed/'scan.lsr','--codec',renamed/'codec.lsr','--library',library_path,'--route','reuse','--output',stale_library_output],'stale-library-source-reject')
        result=json.loads(stale_library_output.read_text()) if stale_library_output.is_file() else {}
        report['controls']['stale-library-source']={'detected':command['exit']!=0 and not result.get('all_proved',False),'status':result.get('status'),'error':result.get('error')}
        report['success']=all(t['routes'][r]['all_proved'] for t in report['trials'] for r in ['direct','reuse']) and all(c['detected'] for c in report['controls'].values())
    except (RuntimeError,ValueError,KeyError,OSError) as error:report.update(success=False,error=str(error))
    report['inputs_after']=hashes(input_paths)
    report['input_drift']={path:{'before':value,'after':report['inputs_after'].get(path)} for path,value in report['inputs_before'].items() if report['inputs_after'].get(path)!=value}
    if report['input_drift']:report['success']=False
    report['total_wall_seconds']=time.perf_counter()-started;report['finish_utc']=datetime.now(timezone.utc).isoformat()
    report['automated_command_count']=len(runner.runs)
    baseline=[t for t in report['trials'] if t['name']=='baseline']
    report['baseline_summary']={route:{'median_fresh_process_seconds':statistics.median(t['routes'][route]['process']['wall_seconds'] for t in baseline),
                                      'median_caller_query_seconds':statistics.median(t['routes'][route]['caller_query_seconds'] for t in baseline)} for route in ['direct','reuse']} if baseline else {}
    (out/'summary.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps({'success':report['success'],'summary':str(out/'summary.json'),'seconds':report['total_wall_seconds'],'error':report.get('error')}))
    return 0 if report['success'] else 2

if __name__=='__main__':raise SystemExit(main())


--- FILE experiments/0002.000-verification/complete/reuse/bridge/src/main.rs SHA256 9074a21a354a8dd4e7b63e5d4cdc00115c0f579f26d1acae15e48a883c26e8e1 ---
//! @ref LLP 0002.000#62-baselines-edits-and-measurements — typed AST extraction for the real range consumer
use laser_core::{FileId, Json, diag::Diagnostics};
use laser_sema::{Res, Tables};
use laser_syntax::ast::*;

type R<T> = Result<T, String>;
fn obj(entries: Vec<(&str, Json)>) -> Json {
    let mut out = Json::object();
    for (key, value) in entries {
        out.set(key, value);
    }
    out
}
fn arr(values: Vec<Json>) -> Json {
    Json::Array(values)
}
fn list(tag: &str, mut values: Vec<Json>) -> Json {
    values.insert(0, tag.into());
    arr(values)
}
fn path(p: &Path) -> R<String> {
    if p.segments.iter().any(|s| !s.args.is_empty()) {
        return Err("generic path".into());
    }
    Ok(p.segments
        .iter()
        .map(|s| s.name.name.as_str())
        .collect::<Vec<_>>()
        .join("."))
}
fn ty(t: &Type) -> R<String> {
    Ok(match &t.kind {
        TypeKind::Path(p) => p
            .segments
            .iter()
            .map(|s| {
                if s.args.is_empty() {
                    Ok(s.name.name.clone())
                } else {
                    Ok(format!(
                        "{}<{}>",
                        s.name.name,
                        s.args.iter().map(ty).collect::<R<Vec<_>>>()?.join(",")
                    ))
                }
            })
            .collect::<R<Vec<_>>>()?
            .join("."),
        TypeKind::View {
            mutable: false,
            elem,
        } => format!("[]{}", ty(elem)?),
        TypeKind::Tuple(xs) => format!("({})", xs.iter().map(ty).collect::<R<Vec<_>>>()?.join(",")),
        _ => return Err("unsupported type".into()),
    })
}
fn pat(p: &Pattern) -> R<Json> {
    Ok(match &p.kind {
        PatternKind::Binding { name, sub: None } => list("bind", vec![name.name.as_str().into()]),
        PatternKind::Path(p) => list("variant", vec![path(p)?.into()]),
        PatternKind::Tuple(xs) => list("tuple", xs.iter().map(pat).collect::<R<_>>()?),
        PatternKind::TupleStruct { path: p, fields } => list(
            "variant",
            vec![
                path(p)?.into(),
                arr(fields.iter().map(pat).collect::<R<_>>()?),
            ],
        ),
        _ => return Err("unsupported pattern".into()),
    })
}
struct Extract<'a> {
    tables: &'a Tables,
}
impl Extract<'_> {
    fn expr(&self, e: &Expr) -> R<Json> {
        let t = self.tables.types.get(&e.id).ok_or("untyped expression")?;
        let node = match &e.kind {
            ExprKind::Path(p) => {
                let resolution = self
                    .tables
                    .resolutions
                    .get(&p.id)
                    .or_else(|| self.tables.resolutions.get(&e.id))
                    .ok_or_else(|| format!("unresolved path {}", path(p).unwrap_or_default()))?;
                let Res::Def(id) = resolution else {
                    return Err("non-definition path".into());
                };
                let d = self.tables.def(*id);
                list(
                    "name",
                    vec![
                        path(p)?.into(),
                        format!("{:?}", d.kind).into(),
                        d.name.as_str().into(),
                        d.parent
                            .map(|p| self.tables.def(p).name.as_str())
                            .unwrap_or("")
                            .into(),
                    ],
                )
            }
            ExprKind::Lit(Lit::Int(n)) if *n < 256 => list("int", vec![(*n as u32).into()]),
            ExprKind::Lit(Lit::Bool(b)) => list("bool", vec![(*b).into()]),
            ExprKind::Call { callee, args } => list(
                "call",
                vec![
                    self.expr(callee)?,
                    arr(args.iter().map(|x| self.expr(x)).collect::<R<_>>()?),
                ],
            ),
            ExprKind::MethodCall {
                receiver,
                method,
                turbofish,
                args,
            } if turbofish.is_empty() => {
                let method_res = self.tables.methods.get(&e.id).ok_or("unresolved method")?;
                let d = self.tables.def(method_res.fn_def);
                list(
                    "method",
                    vec![
                        self.expr(receiver)?,
                        method.name.as_str().into(),
                        d.builtin.as_deref().unwrap_or("").into(),
                        arr(args.iter().map(|x| self.expr(x)).collect::<R<_>>()?),
                    ],
                )
            }
            ExprKind::List(xs) => list("list", xs.iter().map(|x| self.expr(x)).collect::<R<_>>()?),
            ExprKind::Tuple(xs) => {
                list("tuple", xs.iter().map(|x| self.expr(x)).collect::<R<_>>()?)
            }
            ExprKind::Unary {
                op: UnOp::Not,
                expr,
            } => list("not", vec![self.expr(expr)?]),
            ExprKind::Binary { op, lhs, rhs }
                if matches!(op, BinOp::Lt | BinOp::Ge | BinOp::And) =>
            {
                list(
                    "binary",
                    vec![op.symbol().into(), self.expr(lhs)?, self.expr(rhs)?],
                )
            }
            ExprKind::If { cond, then, else_ } => list(
                "if",
                vec![
                    self.expr(cond)?,
                    self.block(then)?,
                    else_
                        .as_ref()
                        .map(|x| self.expr(x))
                        .transpose()?
                        .unwrap_or(Json::Null),
                ],
            ),
            ExprKind::Block(b) => list("block", vec![self.block(b)?]),
            ExprKind::Match { scrutinee, arms } => {
                if arms.iter().any(|a| a.guard.is_some()) {
                    return Err("match guard".into());
                }
                list(
                    "match",
                    vec![
                        self.expr(scrutinee)?,
                        arr(arms
                            .iter()
                            .map(|a| Ok(arr(vec![pat(&a.pat)?, self.expr(&a.body)?])))
                            .collect::<R<_>>()?),
                    ],
                )
            }
            ExprKind::For {
                label: None,
                pat: p,
                iter,
                body,
            } => list("for", vec![pat(p)?, self.expr(iter)?, self.block(body)?]),
            ExprKind::Return(Some(x)) => list("return", vec![self.expr(x)?]),
            _ => return Err(format!("unsupported expression at {}", e.span.start)),
        };
        Ok(obj(vec![("type", format!("{t:?}").into()), ("node", node)]))
    }
    fn block(&self, b: &Block) -> R<Json> {
        Ok(arr(b
            .stmts
            .iter()
            .map(|s| {
                Ok(match &s.kind {
                    StmtKind::Let {
                        mutable,
                        pat: p,
                        ty: None,
                        init,
                    } => list("let", vec![(*mutable).into(), pat(p)?, self.expr(init)?]),
                    StmtKind::Assign {
                        target,
                        op: None,
                        value,
                    } => list("assign", vec![self.expr(target)?, self.expr(value)?]),
                    StmtKind::Expr(e) => list("expr", vec![self.expr(e)?]),
                    _ => return Err("unsupported statement".into()),
                })
            })
            .collect::<R<_>>()?))
    }
}
// The admitted fragment uses spelling-keyed environments. Reject shadowing
// globally within each function instead of pretending nested names are identical.
fn check_bindings(value: &Json, seen: &mut std::collections::BTreeSet<String>) -> R<()> {
    match value {
        Json::Array(xs) => {
            if xs.first().and_then(Json::as_str) == Some("bind") && xs.len() == 2 {
                let name = xs[1].as_str().ok_or("malformed binder")?;
                if !seen.insert(name.to_string()) {
                    return Err(format!("duplicate or shadowed binder {name}"));
                }
            }
            if xs.first().and_then(Json::as_str) == Some("let") && xs.len() == 4 {
                if let Some(Json::Array(node)) = xs[3].get("node") {
                    if node.first().and_then(Json::as_str) == Some("name")
                        && matches!(node.get(2).and_then(Json::as_str), Some("Local" | "Param"))
                    {
                        return Err("direct-name let aliases are outside the reuse fragment".into());
                    }
                }
            }
            for child in xs {
                check_bindings(child, seen)?;
            }
        }
        Json::Object(xs) => {
            for (_, child) in xs {
                check_bindings(child, seen)?;
            }
        }
        _ => {}
    }
    Ok(())
}
// This bounded experiment admits tail expressions only. Reject every explicit
// return, including returns hidden in operand/argument blocks, before proving.
fn reject_returns(value: &Json) -> R<()> {
    match value {
        Json::Object(xs) => {
            if let Some(Json::Array(node)) = value.get("node") {
                if node.first().and_then(Json::as_str) == Some("return") {
                    return Err("all explicit returns are outside the reuse fragment".into());
                }
            }
            for (_, child) in xs {
                reject_returns(child)?;
            }
        }
        Json::Array(xs) => {
            for child in xs {
                reject_returns(child)?;
            }
        }
        _ => {}
    }
    Ok(())
}
fn extract(codec: &str, source: &str) -> R<Json> {
    let mut diagnostics = Diagnostics::new();
    let (c, next) = laser_syntax::parse_file(FileId(0), codec, 0, &mut diagnostics);
    let (s, _) = laser_syntax::parse_file(FileId(1), source, next, &mut diagnostics);
    if !diagnostics.items.is_empty() {
        return Err(format!("parse: {:?}", diagnostics.items));
    }
    if c.items.len() != 3 || s.items.len() != 2 {
        return Err("exactly codec enum/two functions and two consumer functions required".into());
    }
    let files = vec![c, s];
    let tables = laser_sema::check_package(&files, &mut diagnostics);
    if diagnostics.has_errors() {
        return Err(format!("sema: {:?}", diagnostics.items));
    }
    let ex = Extract { tables: &tables };
    let mut functions = vec![];
    for (item, expected) in files[1]
        .items
        .iter()
        .zip(["scan_range_gte_lt", "scan_contains"])
    {
        let ItemKind::Fn(f) = &item.kind else {
            return Err("function required".into());
        };
        if !item.attrs.is_empty()
            || !item.is_pub
            || f.name.name != expected
            || f.is_async
            || !f.generics.is_empty()
            || f.self_param.is_some()
            || !f.uses.is_empty()
            || !f.requires.is_empty()
            || !f.ensures.is_empty()
        {
            return Err("unsupported function envelope".into());
        }
        let FnBody::Block(body) = &f.body else {
            return Err("body required".into());
        };
        let params = f
            .params
            .iter()
            .map(|p| {
                if p.mode != ParamMode::Default || !p.attrs.is_empty() {
                    return Err("unsupported param envelope".into());
                }
                Ok(arr(vec![p.name.name.as_str().into(), ty(&p.ty)?.into()]))
            })
            .collect::<R<Vec<_>>>()?;
        let effects = f.effects.as_ref().ok_or("explicit effects required")?;
        if !effects.plus.is_empty()
            || effects
                .effects
                .iter()
                .map(|e| e.name.as_str())
                .collect::<Vec<_>>()
                != ["alloc", "trap"]
        {
            return Err("effects changed".into());
        }
        let serialized_body = ex.block(body)?;
        let mut seen = std::collections::BTreeSet::new();
        for param in &f.params {
            if !seen.insert(param.name.name.clone()) {
                return Err("duplicate parameter".into());
            }
        }
        check_bindings(&serialized_body, &mut seen)?;
        reject_returns(&serialized_body)?;
        functions.push(obj(vec![
            ("name", expected.into()),
            ("params", arr(params)),
            (
                "return",
                ty(f.ret.as_ref().ok_or("return required")?)?.into(),
            ),
            ("body", serialized_body),
        ]));
    }
    Ok(obj(vec![
        ("schema", "laser-real-reuse-v1".into()),
        ("functions", arr(functions)),
    ]))
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let result = (|| {
        if args.len() != 2 {
            return Err("usage: reuse-bridge CODEC SOURCE".into());
        }
        extract(
            &std::fs::read_to_string(&args[0]).map_err(|e| e.to_string())?,
            &std::fs::read_to_string(&args[1]).map_err(|e| e.to_string())?,
        )
    })();
    match result {
        Ok(ir) => println!("{}", ir.to_string_compact()),
        Err(e) => {
            eprintln!("unsupported extraction: {e}");
            std::process::exit(2);
        }
    }
}


--- FILE experiments/0002.000-verification/complete/run.py SHA256 297c1a7aa17cc6468666ab198efd15c17cb040a4f5e1bc4f2e2695f3eae8c5d3 ---
#!/usr/bin/env python3
"""Fresh complete-branch proof, independent Pilot checks, and failure controls.

Research evidence only: this runner adds no production verifier or CI gate.
"""
from __future__ import annotations

import argparse
import copy
import gzip
import hashlib
import importlib.metadata
import json
import os
import platform
import random
import re
import resource
import subprocess
import sys
import time
from pathlib import Path

import z3

from semantics import canonical_hash, concrete_batch, load_ir

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXPERIMENT = HERE.parent
SOURCE = ROOT / "examples/key_encoder/codec.lsr"
BRIDGE = EXPERIMENT / "bridge/target/debug/codec-bridge"
ORACLE = HERE / "pilot/target/debug/complete-pilot-oracle"
LASER = ROOT / "target/debug/laser"


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def save(path, value):
    Path(path).write_text(json.dumps(value, indent=2) + "\n")


def inputs():
    paths = [SOURCE, ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "std/prelude.lsr"]
    for directory in (ROOT / "crates", EXPERIMENT / "bridge", HERE):
        paths.extend(p for p in directory.rglob("*") if p.is_file()
                     and not {"target", "raw", "__pycache__"}.intersection(p.relative_to(directory).parts)
                     and not (directory == HERE and "reuse" in p.relative_to(directory).parts)
                     and p.suffix in (".rs", ".py", ".lsr", ".toml", ".lock", ".json", ".jsonl"))
    package = Path(z3.__file__).parent
    paths += [Path(sys.executable).resolve()]
    paths += [p for p in package.rglob("*") if p.is_file() and p.suffix in (".py", ".dylib", ".so")]
    return {str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path): sha(path)
            for path in sorted(set(paths))}


class Run:
    def __init__(self, output):
        self.output = output
        self.commands = []

    def command(self, name, command, stdin=None, timeout=300):
        start = time.perf_counter()
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        stdout, stderr = self.output / (name + ".stdout.log"), self.output / (name + ".stderr.log")
        with stdout.open("w") as out, stderr.open("w") as err:
            process = subprocess.Popen([str(arg) for arg in command], cwd=ROOT,
                                       stdin=subprocess.PIPE if stdin is not None else subprocess.DEVNULL,
                                       stdout=out, stderr=err, text=True)
            timed_out = False
            try:
                process.communicate(stdin, timeout=timeout)
            except subprocess.TimeoutExpired:
                timed_out = True
                process.kill()
                process.communicate()
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        result = {"name": name, "command": [str(arg) for arg in command], "pid": process.pid,
                  "exit": process.returncode, "timed_out": timed_out,
                  "wall_seconds": time.perf_counter() - start,
                  "child_cpu_seconds": after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime,
                  "children_cumulative_peak_rss_bytes": after.ru_maxrss * (1 if sys.platform == "darwin" else 1024),
                  "stdout": str(stdout), "stderr": str(stderr)}
        self.commands.append(result)
        save(self.output / "commands.json", self.commands)
        print(json.dumps({"step": name, "exit": result["exit"], "seconds": round(result["wall_seconds"], 3)}), flush=True)
        return result


def read_json(path):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return None


def valid_report(report, ir, command):
    if command["exit"] != 0 or command["timed_out"] or not isinstance(report, dict):
        return False
    if report.get("schema") != "laser-codec-complete-proof-report-v1" or report.get("status") is not None:
        return False
    if report.get("source") != ir["source"] or report.get("ir_sha256") != ir["ir_sha256"]:
        return False
    goals = report.get("goals", [])
    if len(goals) != 7 or {g.get("goal") for g in goals} != {"G0" + str(i) for i in range(1, 8)}:
        return False
    queries = report.get("queries", [])
    by_name = {q.get("name"): q for q in queries}
    if len(by_name) != len(queries):
        return False
    for goal in goals:
        names = goal.get("queries", [])
        if not names or any(name not in by_name for name in names):
            return False
        if goal.get("status") == "proved" and any(by_name[name].get("status") != "proved" for name in names):
            return False
    for key in ("query_artifact", "semantics_artifact"):
        artifact = report.get(key, {})
        path = Path(artifact.get("path", ""))
        if not path.is_file() or sha(path) != artifact.get("sha256"):
            return False
    return True


def all_proved(report, ir, command):
    expected = {"nonvacuity." + name for name in (
        "decode-entry", "normal", "truncated", "large-length-overflow",
        "high-cursor-overflow", "roundtrip", "output-prefix", "abstract-capacity")}
    return (valid_report(report, ir, command)
            and all(g["status"] == "proved" for g in report["goals"])
            and report.get("nonvacuity", {}).get("status") == "satisfiable"
            and set(report.get("nonvacuity", {}).get("queries", [])) == expected
            and {q["name"] for q in report["queries"] if q.get("query_kind") == "nonvacuity"} == expected
            and all(q["status"] == "satisfiable" for q in report["queries"] if q.get("query_kind") == "nonvacuity"))


def cases():
    rng = random.Random(20261023)
    low, high = -(1 << 63), (1 << 63) - 1
    integers = {low, low + 1, -1, 0, 1, high - 1, high}
    for bit in range(0, 64, 4):
        for sign in (-1, 1):
            for delta in (-1, 0, 1):
                value = sign * (1 << bit) + delta
                if low <= value <= high:
                    integers.add(value)
    integers.update(rng.randint(low, high) for _ in range(40))
    result = [{"kind": "encode", "n": str(n), "output": prefix}
              for n in sorted(integers) for prefix in ([], [0, 255, 2, 128])]
    old_values = [{"kind": "Null"}, {"kind": "Bool", "value": True},
                  {"kind": "Int", "value": str(low)}, {"kind": "String", "value": "prefix\u0000\u03bb"}]
    payloads = [[0] * 8, [255] * 8, [128] + [0] * 7, [127] + [255] * 7]
    payloads += [[rng.randrange(256) for _ in range(8)] for _ in range(32)]
    for n in sorted(integers):
        payloads.append(list((n + (1 << 63)).to_bytes(8, "big")))
    for prefix in ([], [9, 8], [0, 1, 1, 3, 97, 0, 0]):
        for payload in payloads:
            for suffix in ([], [255, 0, 17]):
                result.append({"kind": "decode", "input": prefix + [2] + payload + suffix,
                               "offset": str(len(prefix) + 1), "output": old_values})
        for length in range(8):
            result.append({"kind": "decode", "input": prefix + [2] + payloads[2][:length],
                           "offset": str(len(prefix) + 1), "output": old_values})
    return {"seed": 20261023, "cases": result}


def replace_once(source, old, new):
    if old not in source:
        raise ValueError("mutation anchor missing: " + old)
    return source.replace(old, new, 1)


def variants(source):
    yield "original", source, "proved"
    renamed = source
    for old, new in (("offset", "cursor"), ("high", "first_byte"), ("n", "number"), ("i", "step")):
        renamed = re.sub(r"\b" + old + r"\b", new, renamed)
    yield "rename", renamed, "proved"
    yield "reassociate", replace_once(source, "n * 256 + input[offset] as i64", "input[offset] as i64 + n * 256"), "proved"
    yield "redundant_guard", replace_once(source, "let high = (input[offset]", "if false { return None }\n        let high = (input[offset]"), "proved"
    changes = [
        ("guard9", "input.len() - offset < 8", "input.len() - offset < 9"),
        ("guard7", "input.len() - offset < 8", "input.len() - offset < 7"),
        ("absolute_high_index", "let high = (input[offset]", "let high = (input[0]"),
        ("absolute_loop_index", "n * 256 + input[offset]", "n * 256 + input[0]"),
        ("absolute_cursor_branch", "let high = (input[offset]", "let high = (input[if offset == 1 { offset } else { 0 }]"),
        ("wrong_order", "((7 - i) * 8) as i64", "(i * 8) as i64"),
        ("wrong_tag", "out.push(2)", "out.push(3)"),
        ("extra_append", "out.push(2)", "out.push(2)\n        out.push(2)"),
        ("wrong_multiplier", "n * 256 + input[offset]", "n * 255 + input[offset]"),
        ("overflow_sensitive", "n * 256 + input[offset] as i64", "(n + input[offset] as i64) * 256"),
        ("encoder_partial_trap", "((7 - i) * 8) as i64", "if i == 3 { 64 as i64 } else { ((7 - i) * 8) as i64 }"),
        ("early_none", "if input.len() - offset < 8", "if offset > 1 { return None }\n        if input.len() - offset < 8"),
        ("erase_prefix", "values.push(Value.Int(n))", "values = List.empty()\n        values.push(Value.Int(n))"),
    ]
    for name, old, new in changes:
        expected = "rejected" if name == "erase_prefix" else "not_proved" if name == "wrong_multiplier" else "counterexample"
        yield name, replace_once(source, old, new), expected
    yield "unsupported_effect", replace_once(source, "out.push(2)", "assert(true)\n        out.push(2)"), "rejected"


def compare(actual, model):
    keys = ("status", "trap", "offset", "output", "input")
    if not isinstance(actual, dict) or len(actual.get("cases", [])) != len(model["cases"]):
        return [{"error": "oracle result count/schema mismatch"}]
    return [{"case": i, "actual": {k: left.get(k) for k in keys}, "model": {k: right.get(k) for k in keys}}
            for i, (left, right) in enumerate(zip(actual["cases"], model["cases"]))
            if any(left.get(k) != right.get(k) for k in keys)]


def failure_controls(run, ir_path, baseline_report, baseline_command):
    ir = load_ir(ir_path)
    controls = []
    def record(name, passed, **details):
        controls.append({"name": name, "passed": bool(passed), **details})
    for name, alter in (("missing_goal", lambda r: r["goals"].pop()),
                        ("unknown", lambda r: r["goals"][0].update(status="unknown")),
                        ("unproved_query", lambda r: r["queries"][0].update(status="unknown")),
                        ("stale_ir", lambda r: r.update(ir_sha256="0" * 64)),
                        ("vacuous", lambda r: r["nonvacuity"].update(status="unestablished"))):
        changed = copy.deepcopy(baseline_report)
        alter(changed)
        record(name, not all_proved(changed, ir, baseline_command), kind="classifier regression")
    record("failed_launch_with_old_report", not all_proved(baseline_report, ir, {"exit": 1, "timed_out": False}), kind="classifier regression")
    record("malformed_report", not all_proved([], ir, baseline_command), kind="classifier regression")
    stale_source = run.output / "stale-source.lsr"
    stale_source.write_text(Path(ir["source"]["path"]).read_text())
    stale = copy.deepcopy(ir)
    stale["source"]["path"] = str(stale_source)
    stale["ir_sha256"] = canonical_hash({k: v for k, v in stale.items() if k != "ir_sha256"})
    stale_path = run.output / "stale.ir.json"
    save(stale_path, stale)
    stale_source.write_text(stale_source.read_text() + "\n// changed after extraction\n")
    report_path = run.output / "stale.proof.json"
    command = run.command("stale-proof", [sys.executable, HERE / "proofs.py", "--ir", stale_path, "--output", report_path])
    record("actual_changed_source", command["exit"] != 0 and not all_proved(read_json(report_path), stale, command), kind="executed control")
    report_path = run.output / "timeout.proof.json"
    command = run.command("timeout-proof", [sys.executable, HERE / "proofs.py", "--ir", ir_path, "--output", report_path, "--timeout-ms", "1"])
    report = read_json(report_path)
    record("actual_timeout", not all_proved(report, ir, command) and any(q.get("status") == "unknown" for q in (report or {}).get("queries", [])), kind="executed control")
    # -S omits site-packages. Even an old valid report at the output path cannot
    # make the failed current process a successful verification.
    report_path = run.output / "missing-z3.proof.json"
    save(report_path, baseline_report)
    command = run.command("missing-z3", [sys.executable, "-S", HERE / "proofs.py", "--ir", ir_path, "--output", report_path])
    record("actual_missing_solver_with_old_report", command["exit"] != 0 and not all_proved(read_json(report_path), ir, command), kind="executed control")
    save(run.output / "failure-controls.json", controls)
    return controls


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True)
    parser.add_argument("--only", help="comma-separated development subset; never a complete result")
    args = parser.parse_args()
    output = Path(args.output).resolve()
    output.mkdir(parents=True, exist_ok=False)
    run = Run(output)
    started = time.time()
    before = inputs()
    save(output / "inputs-before.json", before)
    builds = []
    for name, manifest in (("bridge", EXPERIMENT / "bridge/Cargo.toml"), ("oracle", HERE / "pilot/Cargo.toml"), ("laser", ROOT / "Cargo.toml")):
        builds.append(run.command(name + "-build", ["cargo", "build", "--manifest-path", manifest]))
    if any(c["exit"] != 0 for c in builds):
        save(output / "summary.json", {"status": "build-failed", "commands": run.commands})
        return 1
    probe = run.command("numeric-primitives", [ORACLE, "--primitive-probes"])
    full_source = run.command("whole-source-pilot", [LASER, "test", ROOT / "examples/key_encoder"])
    request = cases()
    save(output / "cases.json", request)
    results = []
    baseline = None
    baseline_actual = None
    selected = set(args.only.split(",")) if args.only else None
    for name, source, expected in variants(SOURCE.read_text()):
        if selected is not None and name not in selected:
            continue
        path = output / (name + ".lsr")
        path.write_text(source)
        extraction = run.command(name + ".extract", [sys.executable, EXPERIMENT / "bridge/extract.py", "--complete", path])
        result = {"name": name, "expected": expected, "source_sha256": sha(path), "passed": False}
        results.append(result)
        if extraction["exit"] != 0:
            result.update(extraction="rejected", passed=expected == "rejected")
            continue
        ir_path = output / (name + ".ir.json")
        ir_path.write_bytes(Path(extraction["stdout"]).read_bytes())
        ir = load_ir(ir_path)
        result["ir_sha256"] = ir["ir_sha256"]
        oracle = run.command(name + ".pilot", [ORACLE, path], json.dumps(request))
        actual = read_json(oracle["stdout"])
        model = concrete_batch(ir, request)
        (output / (name + ".model.json.gz")).write_bytes(gzip.compress(json.dumps(model).encode(), mtime=0))
        mismatches = compare(actual, model)
        save(output / (name + ".comparison.json"), {"cases": len(request["cases"]), "mismatches": mismatches,
             "compared": ["status", "trap", "absolute offset", "exact output including prefix", "input frame"],
             "not_compared": ["span (different expression-level locations)", "reads/pushes (not public Pilot traces)"]})
        result["correspondence"] = oracle["exit"] == 0 and not mismatches
        result["mismatches"] = len(mismatches)
        if name == "original":
            baseline_actual = actual
        changed = compare(actual, baseline_actual) if baseline_actual else []
        result["native_differences_from_original"] = len(changed)
        if changed and "case" in changed[0]:
            index = changed[0]["case"]
            save(output / (name + ".native-counterexample.json"),
                 {"case": request["cases"][index], "original": baseline_actual["cases"][index],
                  "mutated": actual["cases"][index], "kind": "actual Pilot source comparison; not a replay of the solver model"})
        proof_path = output / (name + ".proof.json")
        proof = run.command(name + ".proof", [sys.executable, HERE / "proofs.py", "--ir", ir_path,
                                               "--output", proof_path, "--timeout-ms", "5000"], timeout=180)
        report = read_json(proof_path)
        valid = valid_report(report, ir, proof)
        result["goals"] = {g["goal"]: g["status"] for g in (report or {}).get("goals", [])}
        result["proof_report_valid"] = valid
        expectation = all_proved(report, ir, proof) if expected == "proved" else (
            valid and bool(changed) and any(g["status"] in (
                ("counterexample", "unknown") if expected == "not_proved" else ("counterexample",))
                for g in report["goals"]))
        result["passed"] = result["correspondence"] and expectation and expected != "rejected"
        if name == "original":
            baseline = (ir_path, report, proof)
        save(output / "progress.json", results)
    controls = failure_controls(run, *baseline) if baseline else []
    after = inputs()
    save(output / "inputs-after.json", after)
    bindings = {str(path.relative_to(ROOT)): sha(path) for path in (BRIDGE, ORACLE, LASER)}
    status = ("passed" if results and all(r["passed"] for r in results) and controls and all(c["passed"] for c in controls)
              and before == after and all(c["exit"] == 0 for c in (probe, full_source)) and not args.only else "incomplete-or-failed")
    summary = {"schema": "laser-complete-experiment-v1", "status": status,
               "started_unix": started, "wall_seconds": time.time() - started,
               "python": platform.python_version(), "python_binary_sha256": sha(Path(sys.executable).resolve()),
               "z3_package": importlib.metadata.version("z3-solver"), "binaries": bindings,
               "input_manifest_unchanged": before == after, "input_files": len(before),
               "cases_per_variant": len(request["cases"]), "variants": results, "failure_controls": controls,
               "full_source_pilot": full_source, "numeric_primitive_probes": probe,
               "cost_scope": "measured execution wall and child CPU; cumulative child peak RSS is not per-command peak; authoring and review costs reported separately",
               "commands": run.commands}
    save(output / "summary.json", summary)
    print(json.dumps({"status": status, "output": str(output), "cases": len(request["cases"]), "variants": len(results)}))
    return 0 if status == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())


--- FILE experiments/0002.000-verification/complete/PROOFS.md SHA256 3c9a4293d4194e48ec696b23fec640712572dac8526434f8cfcf7d1c44e51fc3 ---
# Complete integer branch experiment

[observed] This sidecar consumes `laser-codec-integer-complete-ir-v1`, emitted
by the repository parser/checker bridge. It executes every translated statement
in the selected `Value.Int` encoder and tag `2` decoder branches. It preserves
absolute input indices, source operation order, conditional and short-circuit
evaluation, checked arithmetic and casts, each cursor write, `return None`, and
every output push. It adds no production language or evaluator feature.
The scope follows [LLP 0002.000 §6](../../../llp/0002.000-cheaper-formal-verification.research.md#6-how-to-find-out-whether-this-is-cheaper).
The source is [codec.lsr](../../../examples/key_encoder/codec.lsr); primitive
correspondence is based on [numbers.rs](../../../crates/laser-pilot/src/numbers.rs),
[expression evaluation](../../../crates/laser-pilot/src/eval/expr.rs),
[statement evaluation](../../../crates/laser-pilot/src/eval/stmt.rs),
[collection primitives](../../../crates/laser-pilot/src/builtins/collections.rs),
and [numeric storage](../../../crates/laser-pilot/src/value.rs).

[observed] `semantics.py` provides the symbolic interpreter and
`concrete_result(ir, branch, n=..., input=..., offset=..., output=...)` for
successful-host differential checks. The concrete result includes the exact
`Continue`, `None`, `Trap`, or explicit capacity `HostAbort` status, trap code,
absolute final offset, output list including its prior prefix, ordered completed
pushes, ordered successful reads, and source spans. A completed selected decoder
branch is `Continue`; it is not the whole decoder's `Some(values)` return.

[observed] `proofs.py` performs one complete symbolic expansion of the actual
fixed source loops. Nine encoder pushes and eight decoder reads are program
bounds, not sampled loop cutoffs. Other source-constant loop bounds up to the
experiment's expansion resource limit are interpreted with their actual value;
larger bounds yield `unsupported`, never a proof at a smaller bound. Guards of
`9`, absolute `input[0]`, and direct absolute cursor observations are translated
and evaluated; their obligations may fail. They are not rejected simply for
violating the frozen codec specification.

[observed] Solver claims use Z3 package `4.15.3.0`, library `4.15.3`. `unsat` is
trusted. There is no Lean proof, independently checked certificate, or proved
source translator. Saved compressed SMT2 inputs reproduce the queries but are
not certificates. Every query retains its status, direct goal dependencies,
elapsed wall/CPU time, solver statistics, and counterexample or unknown reason.
An unproved prerequisite prevents a dependent claim from being reported proved.
The artifact binding includes the source and complete IR hashes; the enclosing
runner binds translator, parser/checker, semantics, solver, and other inputs.

[observed] Numeric terms use signed BV128 to match Pilot's `i128` value storage.
Addition, subtraction, and multiplication widen to BV256 before checking the
actual source expression's primitive range and narrowing. Shifts check their
source-kind count; right shift is signed. Bit operations act on the actual
two's-complement storage value. This representation covers all `i64` inputs
and every nonnegative 64-bit host length without signed BV64 misinterpretation.
Input bytes are an unrestricted array into BV8, so byte validity needs no
quantifier. The old encoder prefix is an arbitrary byte array; the old decoder
prefix is an arbitrary array of the actual four-variant Value datatype, with
64-bit Int payloads. No sampled buffer-length cutoff is used.

[observed] Pilot's `Value::size(usize)` does not check the nominal size range.
Consequently `input.len()` may denote a positive value above `2^53-1` in the
host-length overapproximation. The proof models that behavior instead of silently
restricting every buffer to the nominal size maximum. Decoder entry is immediately
after the outer loop's successful tag read and advance:
`1 <= cursor <= min(input_length, 2^53-1)`, with byte `cursor-1` equal to `2`.
The input length and prior output length range over `0..2^64-1`. The type/ownership
entry premises require a valid immutable input view and a uniquely reserved,
disjoint mutable output place; arbitrary aliases are not modeled.

[observed] Successful list push appends one item and preserves the old prefix
and disjoint state. Actual host allocation may fatally abort during argument or
receiver cloning, Vec growth, constructors, frames, heap operations, or other
evaluator transitions. The model permits fatal host abort at any transition as a
safe resource-failure overapproximation. It invents no catchable Laser allocation
error and claims no observable state after fatal abort. Explicit primitive sites
are illustrative, not a complete census of Rust allocation calls. Push at the
abstract host-index maximum also has a fatal capacity outcome. Actual Vec limits
and available memory may cause earlier aborts. Completed `Continue`, `None`, and
Laser `Trap` theorems are conditional on host execution reaching those outcomes.
They do not assert total successful execution for physically unrealizable arrays.
The compressed semantic artifact explicitly records possible fatal resource
outcomes at expression, statement, completed-writeback and branch-exit transitions.

[observed] [Mutating call evaluation](../../../crates/laser-pilot/src/eval/call.rs)
writes the cloned receiver back only after the primitive returns successfully.
Earlier completed pushes remain in the output place when a later numeric check
traps; there is no whole-function rollback. Entry ownership/validity premises
exclude writeback access conflicts. Heap snapshots after a Laser trap record
state for the experiment; they do not imply resumption of a damaged Laser domain.

[inferred] Subject to those entry, primitive, source-correspondence, and solver
assumptions, the seven selected goal statements are:

| Goal | Universal claim |
| --- | --- |
| G01 | Every i64 encodes as exact tag `2` plus eight big-endian bytes of its sign-biased representation, with all source numeric checks satisfied. |
| G02 | Every eight-byte payload has safe actual accumulator intermediates on the normal cursor/length domain, and a completed decoder appends its exact signed value. |
| G03 | The complete selected encoder/decoder composition recovers every i64 at every successful representable absolute cursor, advancing eight and appending once. |
| G04 | For every i64 pair, strict signed order is equivalent to lexicographic order of the exact nine-byte branch results. |
| G05 | For all modeled host lengths and valid branch entries, a bounds trap is unreachable. Normal completion advances eight and appends the exact integer; excessive remaining length or cursor arithmetic has the actual checked overflow outcome. |
| G06 | Every completed normal, None, Laser trap, and explicit capacity outcome preserves each old output-prefix position; normal encoder completion appends exactly the specified nine bytes. |
| G07 | Zero through seven bytes after tag `2` cause None with unchanged cursor/output and zero payload reads or pushes, without a Laser trap. |

[observed] Prefix preservation uses an arbitrary free index within the old
prefix. The solver proves the property for every such index; it does not enumerate
prefix elements or impose a finite sample size. Nonvacuity queries separately
find entries for normal, truncated, excessive-length, and high-cursor domains.
G05 also proves the complete input array and length unchanged on every completed
modeled outcome. Generic fatal resource termination has no observable postcondition.

[observed] This is a complete selected-branch claim, not a proof of the outer
variable-length traversal, other enum/tag arms, UTF-8 handling, all Rust evaluator
paths, arbitrary heap aliases, or eventual resource availability. Differential
Pilot fixtures and source mutation controls can reveal correspondence errors;
their success is testing evidence rather than a proof of correspondence.

