#!/usr/bin/env python3
"""[observed] Generate candidate cuts; every cut and source binding is checked by Lean."""
import hashlib
import json
from pathlib import Path
import re

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
IR = ROOT/'showcase/lexer/fragment/ir'
RAW = ROOT/'raw/ck1z'
CHUNK = 8
PAIRS = {'(': ')', '[': ']', '{': '}', '⟨': '⟩'}


def split_top(text, comma=False):
    out, stack, quoted, escaped, start = [], [], False, False, 0
    for i, c in enumerate(text):
        if quoted:
            if escaped: escaped = False
            elif c == '\\': escaped = True
            elif c == '"': quoted = False
        elif c == '"': quoted = True
        elif c in PAIRS: stack.append(PAIRS[c])
        elif stack and c == stack[-1]: stack.pop()
        elif not stack and (c == ',' if comma else c.isspace()):
            if text[start:i].strip(): out.append(text[start:i].strip())
            start = i+1
    if text[start:].strip(): out.append(text[start:].strip())
    assert not stack and not quoted
    return out


def term(text, start):
    start += len(text[start:])-len(text[start:].lstrip())
    stack, quoted, escaped = [], False, False
    for i in range(start, len(text)):
        c = text[i]
        if quoted:
            if escaped: escaped = False
            elif c == '\\': escaped = True
            elif c == '"': quoted = False
        elif c == '"': quoted = True
        elif c in PAIRS: stack.append(PAIRS[c])
        elif stack and c == stack[-1]:
            stack.pop()
            if not stack: return text[start:i+1]
        elif not stack and c.isspace(): return text[start:i]
    return text[start:]


def field(text, name):
    marker = ' '+name+' :='
    return term(text, text.index(marker)+len(marker))


def concat(names):
    result = '[]'
    for name in reversed(names): result = f'({name} ++ {result})'
    return result


functions, helpers = {}, {}
for path in sorted(IR.glob('F*.lean')):
    source = path.read_text()
    if match := re.search(r'def (fn_\d+) : Function :=', source):
        functions[match[1]] = {'id': match[1], 'name': json.loads(field(source, 'name')),
                             'locals': split_top(field(source, 'locals')[1:-1], True),
                             'body': field(source, 'body'), 'source': str(path.relative_to(ROOT))}
    if match := re.search(r'def (stmt_\d+_\d+) : Stmt :=', source):
        helpers[match[1]] = term(source, match.end())
program_source = (IR/'Program.lean').read_text()
order = re.findall(r'fn_\d+', field(program_source, 'functions'))
HEADER = '''import CheckCost.Contract.Bridge
set_option maxRecDepth 65536
set_option maxHeartbeats 0
open Validator.Showcase.FragmentV1 LaserFragment
'''
(HERE/'Frames').mkdir(exist_ok=True)
(HERE/'Statements').mkdir(exist_ok=True)
records = []
def fingerprint(name):
    result = 1
    for c in name: result = result*257+ord(c)+1
    return result

for number, ident in enumerate(order):
    fn = functions[ident]
    scope = f'CheckCost.Contract.Frames.F{number:02d}'
    lines = [HEADER.replace('Contract.Bridge','Contract.Keyed'),
             '-- @ref LLP 0010.002#2-choices — verified numeric root search; no hash injectivity assumption.',
             f'namespace {scope}', 'open CheckCost.Contract']
    first_root, expected, local_names = {}, [], []
    for i, local in enumerate(fn['locals']):
        name, ty, root = split_top(local[1:-1], True)
        local_names.append(json.loads(name))
        root_value = first_root.setdefault(json.loads(root), i)
        expected.append((i, root_value))
        lines.append(f'def l{i:03d} : Local := {local}')
        lines.append(f'def k{i:03d} : KeyBinding := ⟨⟨l{i:03d}, {i}, {root_value}⟩, {fingerprint(json.loads(name))}, {fingerprint(json.loads(root))}, by rfl, by rfl⟩')
    exported = re.findall(r'cell := (\d+),\s*root := (\d+)', (RAW/f"frame-{fn['name']}.txt").read_text())
    assert expected == [(int(a), int(b)) for a,b in exported], ident
    chunks = [list(range(i, min(i+CHUNK, len(expected)))) for i in range(0, len(expected), CHUNK)]
    for k, indices in enumerate(chunks):
        previous = '[]' if k == 0 else f'ks{k-1:02d}'
        before = '[]' if k == 0 else f'(ks{k-1:02d}.map KeyBinding.value)'
        pairs = '['+', '.join(f'(l{i:03d}, {i})' for i in indices)+']'
        state = '['+', '.join(f'k{i:03d}' for i in range(indices[-1]+1))+']'
        lines += [f'def lc{k:02d} : List (Local × Nat) := {pairs}',
                  f'def hc{k:02d} : List KeyBinding := ['+', '.join(f'k{i:03d}' for i in indices)+']',
                  f'def ks{k:02d} : List KeyBinding := {state}',
                  f'theorem fast{k:02d} : hc{k:02d}.foldlM keyedStep {previous} = .ok ks{k:02d} := by rfl',
                  f'theorem bindCut{k:02d} (tail : List (Local × Nat)) :',
                  f'    (lc{k:02d} ++ tail).foldl bindingStep {before} = tail.foldl bindingStep (ks{k:02d}.map KeyBinding.value) := by',
                  f'  simpa only [List.map_nil] using keyedCut lc{k:02d} tail hc{k:02d} {previous} ks{k:02d} (by rfl) fast{k:02d}']
    last = len(chunks)-1
    lines += [f'theorem indexed_eq : {ident}.locals.zipIdx = {concat([f"lc{k:02d}" for k in range(len(chunks))])} := by rfl',
              f'theorem bindings_eq : {ident}.locals.zipIdx.foldl bindingStep [] = ks{last:02d}.map KeyBinding.value := by',
              '  rw [indexed_eq]', '  rw ['+', '.join(f'bindCut{k:02d}' for k in range(len(chunks)))+']', '  rfl',
              f'end {scope}']
    data = '\n'.join(lines)+'\n'
    (HERE/f'Frames/F{number:02d}').mkdir(exist_ok=True)
    assert len(data.splitlines()) < 1500, (ident,len(data.splitlines()))
    (HERE/f'Frames/F{number:02d}/Data.lean').write_text(data)
    lines = [f'import CheckCost.Contract.Frames.F{number:02d}.Data',
             'set_option maxRecDepth 65536', 'set_option maxHeartbeats 0',
             'open Validator.Showcase.FragmentV1 LaserFragment CheckCost.Contract', f'namespace {scope}',
             f'theorem names_eq : {ident}.locals.map (·.name) = ks{last:02d}.map (fun x => x.value.decl.name) := by rfl',
             f'theorem locals_valid : {ident}.locals.all (·.ty.valid) = true := by decide +kernel',
             f'theorem results_valid : {ident}.results.all Ty.valid = true := by decide +kernel',
             ]
    for k, indices in enumerate(chunks):
        before = '[]' if k == 0 else f'(ks{k-1:02d}.map KeyBinding.nameKey)'
        previous = '(by exact List.nodup_nil)' if k == 0 else f'keys_nd{k-1:02d}'
        keys = '['+', '.join(str(fingerprint(local_names[i])) for i in indices)+']'
        lines += [f'def nk{k:02d} : List Nat := {keys}',
                  f'theorem keys_append{k:02d} : ks{k:02d}.map KeyBinding.nameKey = {before} ++ nk{k:02d} := by rfl',
                  f'theorem keys_chunk{k:02d} : nk{k:02d}.Nodup := by decide +kernel',
                  f'theorem keys_sep{k:02d} : ({before}.all fun a => nk{k:02d}.all (fun b => a != b)) = true := by decide +kernel',
                  f'theorem keys_nd{k:02d} : (ks{k:02d}.map KeyBinding.nameKey).Nodup := by',
                  f'  rw [keys_append{k:02d}]; exact nodup_append_checks {before} nk{k:02d} {previous} keys_chunk{k:02d} keys_sep{k:02d}']
    lines += [f'theorem keys_nodup : (ks{last:02d}.map KeyBinding.nameKey).Nodup := keys_nd{last:02d}']
    lines += [f'theorem names_distinct : distinct ({ident}.locals.map (·.name)) = true := names_distinct_keyed _ _ names_eq keys_nodup']
    lines += [
             f'def frame : Frame := frameOf program {ident} (ks{last:02d}.map KeyBinding.value)',
             f'theorem frame_eq : staticFrame program {ident} = .ok frame :=',
             f'  staticFrame_eq_of program {ident} (ks{last:02d}.map KeyBinding.value) names_distinct locals_valid results_valid bindings_eq',
             f'theorem lookup : program.function {json.dumps(fn["name"])} = .ok {ident} := by rfl',
             f'theorem preflight_ok : preflight program {ident} frame = .ok () := by decide +kernel',
             f'theorem dag_ok : dagPart program {ident} = .ok () := by decide +kernel'
    ]
    for i in range(len(expected)):
        lines += [f'theorem get{i:03d} : frame.binding {json.dumps(local_names[i])} = .ok k{i:03d}.value :=',
                  f'  (congrArg (fun name : Name => frame.binding name) (show {json.dumps(local_names[i])} = k{i:03d}.value.decl.name from rfl)).trans (binding_by_key frame ks{last:02d} rfl k{i:03d} (by rfl))']
    lines += [f'end {scope}']
    text = '\n'.join(lines)+'\n'
    assert len(text.splitlines()) < 1500, (ident,len(text.splitlines()))
    (HERE/f'Frames/F{number:02d}.lean').write_text(text)
    records.append({'number': number, 'id': ident, 'name': fn['name'], 'source': fn['source'],
                    'locals': len(expected), 'chunks': len(chunks)})
(HERE/'Frames.lean').write_text(''.join(f'import CheckCost.Contract.Frames.F{i:02d}\n' for i in range(18)))
(HERE/'facts.json').write_text(json.dumps(records, indent=2)+'\n')
print('frames',len(records),'locals',sum(r['locals'] for r in records),'chunks',sum(r['chunks'] for r in records))


def compact(source):
    out, quoted, escaped = [], False, False
    for c in source:
        if quoted:
            out.append(c)
            if escaped: escaped = False
            elif c == '\\': escaped = True
            elif c == '"': quoted = False
        elif c == '"': quoted = True; out.append(c)
        elif c.isspace():
            if out and out[-1] != ' ': out.append(' ')
        else: out.append(c)
    return ''.join(out).strip()


class Node:
    def __init__(self, source):
        if source in helpers: source = helpers[source]
        self.source = source
        self.words = split_top(source[1:-1] if source.startswith('(') else source)
        self.kind = self.words[0]
        self.positions = {'.seq': [1, 2], '.ite': [1, 3, 4], '.while': [1, 4]}.get(self.kind, [])
        self.children = [Node(self.words[i]) for i in self.positions]
        self.weight = 1+sum(c.weight for c in self.children)
        self.calls = self.kind == '.call' or any(c.calls for c in self.children)


name_to_number = {functions[ident]['name']: i for i, ident in enumerate(order)}
for number, ident in enumerate(order):
    scope = f'CheckCost.Contract.Statements.F{number:02d}'
    fref = f'CheckCost.Contract.Frames.F{number:02d}'
    lines = ['import CheckCost.Contract.Frames', 'import CheckCost.Contract.Expressions', 'set_option maxRecDepth 65536',
             'set_option maxHeartbeats 0', 'set_option linter.unusedSimpArgs false', 'open Validator.Showcase.FragmentV1 LaserFragment',
             'open CheckCost.Contract', f'namespace {scope}']
    counts = {'units': 0, 'composed': 0, 'shells': 0, 'calls': 0}
    serial = [0]
    local_names = {json.loads(split_top(local[1:-1], True)[0]): i for i, local in enumerate(functions[ident]['locals'])}

    def proof_lines(unfold_names, source):
        names = {json.loads(x) for x in re.findall(r'\"(?:[^\"\\]|\\.)*\"', source)}
        getters = [f'{fref}.get{local_names[n]:03d}' for n in sorted(names & local_names.keys())]
        rules = unfold_names+['checkStmt', 'infer_local_rule', 'infer_bool_rule', 'infer_bits_rule', 'infer_len_rule', 'infer_unary_rule', 'infer_binary_rule', 'infer_and_rule', 'infer_or_rule', 'infer_not_rule', 'infer_cast_rule', 'infer_range_rule', 'infer_safe_rule', 'infer_list_nil_rule', 'infer_list_cons_rule', 'List.forIn_cons', 'List.forIn_nil', 'ok_bind', 'pure_eq']+getters
        return ['  simp only ['+', '.join(rules)+']; all_goals decide +kernel']

    def emit(node, depth, lines):
        children = []
        is_unit = not node.children or (node.weight <= 25 and not node.calls)
        if not is_unit:
            for position, child in zip(node.positions, node.children):
                children.append(emit(child, depth+1 if node.kind == '.while' and position == 4 else depth, lines))
        n = f's{serial[0]:04d}'
        serial[0] += 1
        if is_unit:
            source = compact(node.source)
        else:
            words = list(node.words)
            for pos, child in zip(node.positions, children): words[pos] = child
            source = '('+' '.join(words)+')'
        lines.append(f'def {n} : Stmt := {source}')
        goal = f'checkStmt program {fref}.frame {depth} {n} = .ok ()'
        if is_unit and node.kind == '.call':
            counts['calls'] += 1
            _, dst, name, args, site = node.words
            callee = name_to_number[json.loads(name)]
            cref = f'CheckCost.Contract.Frames.F{callee:02d}'
            cfn = order[callee]
            lines += [f'theorem tail_{n} : callTail {fref}.frame {cfn} {cref}.frame {dst} {args} = .ok () := by decide +kernel',
                      f'theorem checked_{n} : {goal} :=',
                      f'  (call_eq program {fref}.frame {depth} {dst} {name} {args} {site} {cfn} {cref}.frame {cref}.lookup {cref}.frame_eq).trans tail_{n}']
        elif is_unit:
            counts['units'] += 1
            lines.append(f'theorem checked_{n} : {goal} := by')
            lines.extend(proof_lines([n], node.source))
        else:
            counts['composed'] += 1
            if node.kind == '.seq':
                proof = f'seq_ok program {fref}.frame {depth} '+' '.join(children)+' '+ ' '.join('checked_'+c for c in children)
            else:
                counts['shells'] += 1
                words = list(node.words)
                for pos in node.positions: words[pos] = '.skip'
                shell = '('+' '.join(words)+')'
                lines.append(f'theorem shell_{n} : checkStmt program {fref}.frame {depth} {shell} = .ok () := by')
                lines.extend(proof_lines([], shell))
                if node.kind == '.ite':
                    proof = f'ite_ok program {fref}.frame {depth} {children[0]} {node.words[2]} {children[1]} {children[2]} '
                else:
                    proof = f'while_ok program {fref}.frame {depth} {children[0]} {node.words[2]} {node.words[3]} {children[1]} '
                proof += ' '.join('checked_'+c for c in children)+f' shell_{n}'
            lines += [f'theorem checked_{n} : {goal} :=', '  '+proof]
        return n

    root = emit(Node(functions[ident]['body']), 0, lines)
    lines += [f'theorem body_eq : {ident}.body = {root} := by rfl',
              f'theorem stmt_ok : checkStmt program {fref}.frame 0 {ident}.body = .ok () := by',
              f'  rw [body_eq]; exact checked_{root}',
              f'theorem function_ok : oneFunction program {ident} = .ok () :=',
              f'  oneFunction_ok program {ident} {fref}.frame {fref}.frame_eq {fref}.preflight_ok stmt_ok {fref}.dag_ok',
              f'end {scope}']
    text = '\n'.join(lines)+'\n'
    assert len(text.splitlines()) < 1500, (ident,len(text.splitlines()))
    (HERE/f'Statements/F{number:02d}.lean').write_text(text)
    records[number]['statements'] = counts
(HERE/'Statements.lean').write_text(''.join(f'import CheckCost.Contract.Statements.F{i:02d}\n' for i in range(18)))
(HERE/'facts.json').write_text(json.dumps(records, indent=2)+'\n')
print('statement units',sum(r['statements']['units'] for r in records),
      'calls',sum(r['statements']['calls'] for r in records),
      'composed',sum(r['statements']['composed'] for r in records))
