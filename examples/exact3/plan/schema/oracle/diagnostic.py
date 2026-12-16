"""Small stock causes replayed in K. The full run re-harvests them from build.rs."""
import json
import os
from pathlib import Path
import subprocess
import sys
import mutate
from validate import cases, ACCEPTED

def samples():
    fields=[dict(name='kind',codec='enum:A'),dict(name='x',codec='u16')]
    schema=dict(formatVersion=7,header=[dict(name='name',codec='string'),dict(name='id',codec='opt:nodes')],
        tables=[dict(name='bindings',fields=fields),dict(name='nodes',fields=fields),
                dict(name='base',fields=fields),
                dict(name='list_maxima',fields=fields,format_extension=True),
                dict(name='resource_pages',fields=fields,format_extension=True,paginated_extension=True)],
        enums={'A':['x']},opcodes=[dict(name='Foo',operands=[]),dict(name='Bar',operands=[]),
                dict(name='Tail',operands=[],format_extension='resource_pages')],
        stdlib=[dict(name='F',params=['string'],returns='string'),
                dict(name='G',params=['"x"'],optional=['""'],returns='number')])
    for label,data in cases(schema):
        if label in ACCEPTED or label=='table_count': continue
        yield label,data
    def change(path,value):
        data=json.loads(json.dumps(schema))
        obj=data
        for key in path[:-1]: obj=obj[key]
        obj[path[-1]]=value
        return data
    for label,path,value in [
        ('field_nonstring',['tables',0,'fields',0,'codec'],17),
        ('table_name_type',['tables',0,'name'],0),
        ('enum_choice_type',['enums','A'],[1]),
        ('header_unknown',['header',0,'codec'],'bad'),
        ('op_unknown_codec',['opcodes',0,'operands'],['bad']),
        ('op_null',['opcodes',0,'operands'],[None]),
        ('op_ext_type',['opcodes',0,'format_extension'],True),
        ('bad_default',['stdlib',0,'optional'],[False]),
        ('bad_return',['stdlib',1,'returns'],0),
        ('bad_params',['stdlib',1,'params'],[0]),
        ('duplicate_second',['tables',2,'fields',1,'name'],'kind'),
        ('bad_second',['tables',2,'fields',0,'codec'],'enum:No"Such'),
        ('missing_enums',['enums'],None),
        ('missing_opcodes',['opcodes'],None),
        ('missing_stdlib',['stdlib'],None),
        ('bad_fields',['tables',2,'fields'],None),
        ('unnamed_header',['header'],[{}]),
        ('no_extensions',['tables'],schema['tables'][:3]),
        ('good_first_extension',['tables',3,'omit_empty_tail'],True),
        ('core_after_extension',['opcodes'],schema['opcodes'][2:]+[dict(name='After',operands=[],format_extension=None)]),
    ]: yield label,change(path,value)
    mixed=change(['tables',1,'fields',0,'codec'],'string')
    mixed['enums']['_a']=123
    yield 'mixed_293',mixed
    mixed=change(['tables',2,'fields',0,'codec'],'bad')
    mixed['header'][0]['codec']='u8'
    yield 'header_before_owned_field',mixed
    mixed=change(['tables',0,'fields',0,'codec'],'bad')
    mixed['header'][0]['codec']='u8'
    yield 'lent_width_before_header',mixed
    yield 'valid_opt_before_bad',change(['header'],[dict(name='id',codec='opt:nodes'),dict(name='bad',codec='i32')])
    yield 'wrong_numeric_default',change(['stdlib',0],dict(name='Num',params=['number'],optional=['other'],returns='number'))
    yield 'literal_then_bad',change(['stdlib'],[schema['stdlib'][1],dict(name='Z',params=['string'],optional=['other'],returns='string')])
    yield 'object_not_array',change(['enums','A'],{})
    yield 'max_version',change(['formatVersion'],4294967295)
    yield 'oversize_version',change(['formatVersion'],4294967296)
    both=change(['enums'],None)
    both['formatVersion']=8
    yield 'shape_before_version',both
    for area in ('enums','opcodes','stdlib','tables'):
        mixed=change(['tables'],schema['tables']+[dict(schema['tables'][-1],fields=[],name='e'+str(i)) for i in range(124)])
        if area=='enums': mixed['enums']['A']=[]
        if area=='opcodes': mixed['opcodes'][0]['operands']=['bad']
        if area=='stdlib': mixed['stdlib'][0]['returns']='bad'
        yield ('late_limit' if area=='tables' else area+'_before_table_limit'),mixed

def compact(data):
    return json.dumps(data,separators=(',',':'))

def harvest(work,rust):
    from products import cause
    folder=work/'cause-reference'
    tables=folder/'plan/tables'
    tables.mkdir(parents=True)
    (folder/'kernel').symlink_to(rust/'kernel')
    (tables/'collection.json').symlink_to(rust/'plan/tables/collection.json')
    answers={}
    for label,data in samples():
        if label=='late_limit':
            # Only the pinned table names satisfy the separate collection
            # generator. It runs before codec.rs enforces this limit.
            data=dict(cases(json.loads((rust/'plan/tables/format.json').read_text())))['table_count']
        (tables/'format.json').write_text(compact(data))
        p=subprocess.run([work/'stock_build'],cwd=tables.parent,env=dict(os.environ,OUT_DIR=str(folder),RUST_BACKTRACE='0'),
                         capture_output=True,text=True,timeout=60)
        assert p.returncode==101,(label,p.stderr)
        answers[label]=cause(p.stderr)
    return answers

def vectors(full=True):
    answers=json.loads(Path('oracle/causes.json').read_text())
    result=[]
    for i,(label,data) in enumerate(samples()):
        text=compact(data)
        if not full and len(text)>2000: continue
        stop=17 if label=='late_limit' else 7
        result.append(f'pub fn test_plan_cause_{i}() -> bool:\n\tfacets no_gc, fuel\n'
            f'\treturn plan_schema_check_cause(input: b{json.dumps(text)}, stop: {stop}, expected: b{json.dumps(answers[label])})\n')
    return '\n'.join(result)

def joined(full):
    lead=Path(os.environ.get('PLAN_SHARED','..'))
    parts=[lead/'types','vendor/base/fields','vendor/base/text','vendor/base/number','vendor/base/radix',
        'vendor/base/pull','vendor/base/ignore','vendor/base/json','vendor/base/digest',
        'cursor','hash','json','digest','value','codec','emit','typed','validate','runtime','descriptors',
        'constants','vocab','rust','generate','handoff','reason','oracle/reason_test']
    return mutate.join(*parts)+vectors(full)

if __name__=='__main__':
    mutate.tests=lambda name:joined('--fast' not in sys.argv)
    mutate.main()
