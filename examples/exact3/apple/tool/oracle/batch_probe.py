"""Replay the original flag indices and every Rust argument through the public arenas."""
import hashlib
import json
from pathlib import Path
import re

import compiler_guard
import shared_checks as shared


def program(rows):
    body=['from "types.lsrk" import AtSpan',
          'from "recipe_rows.lsrk" import AtRecipeRange, at_recipe_append, at_recipe_word, at_recipe_find']
    for idx,r in enumerate(rows):
        data=bytearray()
        cuts=[0]
        for arg in r["argv"]:
            data.extend(arg.encode())
            cuts.append(len(data))
        text='b"'+''.join(f'\\x{x:02x}' for x in data)+'"'
        body.extend(['','@export_abi',f'pub fn test_at_argv_{idx}() -> bool:', '\tfacets fuel',
                     '\tvar recipes: Arena[AtRecipeRange]=arena_new(0)',
                     '\tvar words: Arena[AtSpan]=arena_new(0)',
                     '\tvar data: Arena[u8]=arena_new(0)',
                     f'\tvar ends: FixedArray[u32, {len(cuts)}]=fixed_new()',
                     f'\tlet args={text}'])
        body.extend(f'\tends[{i}]={v}' for i,v in enumerate(cuts))
        body.extend(['\tif not at_recipe_append(edit recipes:, edit words:, edit data:, args:, cuts: ends.as_slice()): return false',
                     '\tlet recipe=recipes.at(0)',
                     f'\tif recipe.start!=0 or recipe.count!={len(cuts)-1} or data.len!=args.len: return false',
                     '\tfor i in 0..<args.len:', '\t\tif data.at(i)!=args[i]: return false',
                     '\tfor i in 0..<recipe.count:',
                     '\t\tlet word=at_recipe_word(recipe:, words:, index: i)',
                     '\t\tif word.start!=ends[i] or word.length!=ends[i+1]-ends[i]: return false'])
        for name,v in zip(('-p','--target','--target-dir'),r['fields'][1:4]):
            body.append(f'\tif at_recipe_find(recipe:, words:, data:, name: b"{name}")!={v}: return false')
        body.append('\treturn true')
    return '\n'.join(body)+'\n'


def verify():
    raw=(shared.root/'catalogue/oracle/vectors.jsonl').read_bytes()
    rows=[v for v in map(json.loads,raw.splitlines()) if 'argv' in v]
    assert rows
    return replay("recipe","recipe_vectors",program(rows),len(rows))


def replay(suite,name,source,count):
    pin=compiler_guard.identity()
    shared.configure(suite)
    folder=shared.work_root/name
    shared.prepare(folder)
    (folder/'batch.lsrk').write_text(source)
    native=shared.run(folder,[shared.env['LASER'],'test','batch.lsrk'])
    assert f'{count}/{count} passed' in native and '3-arm parity' in native
    log=shared.run(folder,[shared.env['LASER'],'build','batch.lsrk','--release','--lean','--target=wasm32','-o','batch.wasm'])
    a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    shared.run(folder,['node',shared.root/'oracle/wasm.js','batch.wasm',str(count)])
    compiler_guard.verify(pin)
    return dict(**pin,native=count,wasm=count,wasm_lean=dict(approved=a,residual=n-a),
                program_sha256=hashlib.sha256(source.encode()).hexdigest())


if __name__=="__main__":
    result=verify()
    (shared.root/'shared/recipe-vectors.json').write_text(json.dumps(result,indent=2)+'\n')
    print(result)
