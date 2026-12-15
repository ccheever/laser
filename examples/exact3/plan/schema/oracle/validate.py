"""Run the original Cargo build executable in a disposable schema directory."""
import copy
import json
import os
import subprocess

ACCEPTED={'valid','max_tables','private_enum','prose','duplicate_header','empty_owned','null_extension','equal_range','op_stdlib','ascending_range'}

def cases(source):
    yield 'valid',source
    def edit(path,value):
        s=copy.deepcopy(source)
        obj=s
        for key in path[:-1]:
            obj=obj[key]
        obj[path[-1]]=value
        return s
    tables=source['tables']
    ops=source['opcodes']
    std=source['stdlib']
    enum=next(iter(source['enums']))
    indexes={t['name']:i for i,t in enumerate(tables)}
    custom=edit(['enums','_my_enum'],['alpha','beta'])
    custom['tables'][-1]['fields'].append(dict(name='extra',codec='enum:_my_enum'))
    for flag in ('component_extension','component_frames_extension','omit_empty_tail'):
        yield 'table_type_'+flag,edit(['tables',0,flag],1)
    for literal in ['bad','"x"','0']:
        choice=edit(['stdlib',0,'params'],['"x"'])
        choice['stdlib'][0]['optional']=[literal]
        yield 'default_literal_'+literal,choice
    yield 'private_enum',custom
    for label,choice in [('equal_range','0..=0'),('ascending_range','0..=1'),('param_descending','1..=0')]:
        s=edit(['stdlib',0,'params'],[choice,'number'])
        s['stdlib'][0]['optional']=[]
        yield label,s
    yield 'op_stdlib',edit(['opcodes',0,'operands'],['enum:Stdlib'])
    yield 'field_stdlib',edit(['tables',0,'fields',0,'codec'],'enum:Stdlib')
    for label,path,v in [
        ('private_type',['enums','_bad'],123),
        ('private_empty',['enums','_empty'],[]),
        ('max_tables',['tables'],tables+[dict(tables[-1],name='e'+str(i)) for i in range(128-len(tables))]),
        ('prose',['_about'],'a'),
        ('duplicate_header',['header',1,'name'],source['header'][0]['name']),
        ('empty_owned',['tables',-1,'fields'],[]),
        ('null_extension',['opcodes',0,'format_extension'],None),
        ('bad_header_name',['header',0,'name'],None),
        ('nodes_width',['tables',indexes['nodes'],'fields'],[]),
        ('bad_pages',['tables',0,'paginated_extension'],1),
        ('invalid_digits',['stdlib',0,'params'],['0..=12x']),
        ('nonfinal_range',['stdlib',0,'params'],['0..=1 | "x"']),
        ('version',['formatVersion'],6),('shape',['formatVersion'],'7'),
        ('missing',['tables'],None),('duplicate',['tables',0,'name'],tables[1]['name']),
        ('missing_lent',['tables',indexes['nodes'],'name'],'no_nodes'),
        ('zero_width',['tables',indexes['bindings'],'fields'],[]),
        ('header_codec',['header',0,'codec'],'str'),('header_ref',['header',1,'codec'],'opt:absent'),
        ('extension_start',['tables',0,'format_extension'],True),
        ('extension_gap',['tables',-1,'format_extension'],False),
        ('base_only',['tables',indexes['list_maxima'],'paginated_extension'],True),
        ('no_group',['tables',-1,'paginated_extension'],False),
        ('both_groups',['tables',-1,'component_extension'],True),
        ('bad_frames',['tables',-1,'component_frames_extension'],True),
        ('early_tail',['tables',1,'omit_empty_tail'],True),
        ('extension_tail',['tables',-1,'omit_empty_tail'],True),
        ('boolean',['tables',0,'format_extension'],0),
        ('field_name',['tables',0,'fields',1,'name'],'kind'),
        ('field_shape',['tables',0,'fields',1,'name'],False),
        ('empty_enum',['enums',enum],[]),('dup_enum',['enums',enum],['a','a']),
        ('enum_length',['enums',enum],['v'+str(i) for i in range(256)]),
        ('duplicate_op',['opcodes',0,'name'],ops[1]['name']),
        ('op_unknown',['opcodes',-1,'format_extension'],'nonexistent'),
        ('op_core_table',['opcodes',-1,'format_extension'],'nodes'),
        ('op_order',['opcodes',0,'format_extension'],'resource_pages'),
        ('op_shape',['opcodes',0,'operands'],None),
        ('dup_std',['stdlib',0,'name'],std[1]['name']),
        ('return_literal',['stdlib',0,'returns'],'"x"'),
        ('locale_type',['stdlib',0,'locale'],1),
        ('optional_type',['stdlib',0,'optional'],True),
        ('too_many_defaults',['stdlib',0,'optional'],['Number.MAX_VALUE']*32),
        ('default_value',['stdlib',0,'optional'],['abc']),
        ('empty_default',['stdlib',0,'optional'],['""']),
        ('table_count',['tables'],tables+[dict(tables[-1],name='e'+str(i)) for i in range(129-len(tables))]),
        ('opcode_count',['opcodes'],[dict(ops[0],name='Op'+str(i)) for i in range(256)]),
        ('stdlib_count',['stdlib'],[dict(std[0],name='F'+str(i)) for i in range(256)]),
    ]:
        yield label,edit(path,v)
    for value in ['bad','enum:absent','idx:missing','opt:missing','range:missing','string',None]:
        yield 'field_'+str(value),edit(['tables',0,'fields',0,'codec'],value)
    for value in ['enum:Unknown','idx:absent','code','i32','bytes','bool','opt:types','range:nodes']:
        yield 'operand_'+value,edit(['opcodes',0,'operands'],[value])
    for value in ['','""','"x" | ','0..=','4..=3','1..=4294967296','bad','"a" | invalid']:
        yield 'param_'+value,edit(['stdlib',0,'params'],[value])
    for i,entry in enumerate(std):
        if entry.get('optional')==['""']:
            yield 'number_default',edit(['stdlib',i,'optional'],['Number.MAX_VALUE'])
            break

def validate(run, work, rust, binary):
    folder=work/'reference'
    tables=folder/'tables'
    tables.mkdir(parents=True)
    (work/'kernel').symlink_to(rust/'kernel')
    (tables/'collection.json').symlink_to(rust/'plan/tables/collection.json')
    output=folder/'out'
    output.mkdir()
    source=json.loads((work/'format.json').read_text())
    answers=[]
    with (work/'validate.bin').open('wb') as out:
        for label,schema in cases(source):
            data=json.dumps(schema,separators=(',',':'),ensure_ascii=False).encode()
            (tables/'format.json').write_bytes(data)
            p=subprocess.run([binary],cwd=folder,env=dict(os.environ,OUT_DIR=str(output)),
                             stdout=subprocess.PIPE,stderr=subprocess.PIPE)
            ok=p.returncode==0
            assert ok==(label in ACCEPTED),(label,p.stderr)
            if not ok: assert b'panicked at' in p.stderr
            answers.append(label)
            out.write(len(data).to_bytes(4,'little')+bytes([ok])+data)
    run(2,'./emit','validate',str(len(answers)))
    return answers
