"""Independent narrow source/operator to AArch64 capsule check. Never executes code."""
import ast, struct
from build import Error


def obligations(source):
    result={}
    for n in ast.walk(ast.parse(source)):
        op=None
        if isinstance(n,ast.BinOp):
            op={ast.BitAnd:'and',ast.BitOr:'or',ast.BitXor:'xor'}.get(type(n.op))
        elif isinstance(n,ast.UnaryOp) and isinstance(n.op,ast.Invert): op='not'
        elif isinstance(n,ast.Call) and isinstance(n.func,ast.Name) and n.func.id=='eor': op='xor'
        if op: result['_rel_op_'+'_'.join(str(x) for x in (n.lineno,n.col_offset,n.end_lineno,n.end_col_offset))]=op
    return result


def verify_operations(source, image):
    # Decode only the closed capsule grammar: operation ABI-result, ABI-inputs; RET.
    # Scalar inputs x0/x1 -> x0, vector inputs v0/v1 -> v0. No memory or flags.
    expected=obligations(source)
    scalar={0x8a010000:'and',0xaa010000:'or',0xca010000:'xor',0xaa2003e0:'not'}
    vector={0x4e211c00:'and',0x4ea11c00:'or',0x6e211c00:'xor',0x6e205800:'not'}
    for name,op in expected.items():
        symbol=image.symbols.get('_'+name)
        if symbol is None: raise Error('missing source operation '+name)
        code,_,_,_=image.text(symbol,8)
        instruction,ret=struct.unpack('<II',code)
        actual=scalar.get(instruction,vector.get(instruction))
        if actual!=op or ret!=0xd65f03c0:
            raise Error(name+': source bitwise '+op+' disagrees with machine operation')
    return expected
