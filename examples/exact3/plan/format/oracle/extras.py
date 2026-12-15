"""Add read-only observations to the named stock cases."""
from pathlib import Path

def instrument(group,text,capture):
    if group=='format':
        mark='assert!(v.tap_conforms(&plan, stations));'
        assert text.count(mark)==1
        text=text.replace(mark,mark+' capture::arity(&plan, stations);')
    # Keep the original assertion expressions and the same return types.
    if group=='query':
        assert text.count('empty.query_params.clear();')==1
        text=text.replace('empty.query_params.clear();',
            'empty.query_params.clear(); capture::cleared(&plan, &empty);')
        assert text.count('plan.validate()')==1
        text=text.replace('plan.validate()', 'capture::invalid(&plan)')
    if group=='list_maxima':
        assert text.count('decoded.list_maximum(')==3
        assert text.count('.conforms(')==3 and text.count('Sha256::digest(')==2
        text='use capture::Observation;\n'+text.replace('.conforms(','.observe(')
        text=text.replace('decoded.list_maximum(','capture::maximum(&decoded, ')
        text=text.replace('Sha256::digest(&bytes)','capture::hashed(&bytes)')
        text=text.replace('use sha2::{Digest, Sha256};','')
    code=Path(__file__).with_name(group+'.rs').read_text()
    return text,capture.rstrip()[:-1]+code+'}\n'
