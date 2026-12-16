"""Differential checks for three ordering rules using the original Rust expressions."""
import json
import shutil
from group_runner import rust, work, oracle, run, evidence


def prepare():
    src=rust/'contract/cli/src'
    lower=(src/'lowered.rs').read_text()
    body=lower[lower.index('let linked = sources'):lower.index('let binds: Vec<&str>')]
    (work/'view_order.rs').write_text('{'+body+'order.push(v.tag); }}')
    retry=(src/'termination.rs').read_text()
    end='out.extend(mapped.into_iter().filter(termination));'
    body=retry[retry.index('let mut index = 0;'):retry.index(end)+len(end)]
    (work/'retry_order.rs').write_text('{'+body+'}')
    rank=next(line for line in (src/'build_advice.rs').read_text().splitlines()
              if 'warnings.sort_by_key(' in line)
    (work/'rank_order.rs').write_text('{'+rank+'}')
    shutil.copyfile(oracle/'orders.rs',work/'orders.rs')
    run(2,'build_orders',['rustc','--edition=2024','orders.rs'])
    return run(2,'orders',['./orders'])


def literal(values):
    return 'b"'+''.join(r'\x%02x'%v for v in values)+'"'


def replay():
    rows=prepare()
    evidence['rungs']['2'][-1]['cases']=len(rows.splitlines())
    for module in ('lowered','placement','build_advice'):
        data=''.join(line for line in rows.splitlines(True) if line.startswith(module+'\t'))
        assert data and data==(oracle/module/'orders.tsv').read_text()
        with (work/(module+'_test.lsrk')).open('a') as stream:
            for row in data.splitlines():
                i,*args,expected=map(json.loads,row.split('\t')[1:])
                stream.write(f'\npub fn test_cli_{module}_order_{i}() -> bool:\n')
                stream.write('\tvar ids: FixedArray[u32,24]=fixed_new()\n')
                if module=='build_advice':
                    stream.write('\tvar result: FixedArray[u32,3]=fixed_new()\n')
                    expr=f'cli_advice_publish(compiled: 0,surfaces: 1,clocks: 2,syntax: false,ranks: {literal(args[0])},edit ids: ids.as_mut_slice(),edit result: result.as_mut_slice())==0'
                elif module=='lowered':
                    expr=f'cli_analysis_views(declared: {literal(args[0])},sources: {literal(args[1])},edit order: ids.as_mut_slice())=={len(expected)}'
                else:
                    expr=f'cli_termination_gather(first: {args[0]},old: {literal(args[1])},retry: {literal(args[2])},edit ids: ids.as_mut_slice())=={len(expected)}'
                stream.write('\treturn '+expr+''.join(f' and ids[{j}]=={v}' for j,v in enumerate(expected))+'\n')
