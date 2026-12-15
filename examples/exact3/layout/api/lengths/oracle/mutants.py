"""Every substitution must compile and disagree with a specific Rust answer."""
import re
import subprocess
from pathlib import Path

seeds=[
 ('decimal exponent','if n>2147483647:','if n>2147483648:'),
 ('decimal number','if digits==0:', 'if digits>0:'),
 ('precision edge','and b>55','and b>54'),
 ('zero trimming','b: as_i32(trailing)','b: 0'),
 ('basis points','exponent: -4','exponent: -3'),
 ('decimal fraction','base_powi(x: f64_to_bits(10.0)', 'base_powi(x: f64_to_bits(11.0)'),
 ('zero','p.coeff_lo==0 and p.coeff_hi==0','p.coeff_lo==0 and p.coeff_hi!=0'),
 ('negation','coefficient: 0-%la_percentage_coefficient(p)','coefficient: la_percentage_coefficient(p)'),
 ('sum overflow','if (y>0 and z<x) or (y<0 and z>x):','if false:'),
 ('alignment of powers','if places>18:', 'if places>17:'),
 ('wide saturation','high.hi!=0 or v.hi<high.lo or lu_less(a: cap, b: v)','false'),
 ('euclidean floor','v.q=lu_plus(a: v.q, b: lu_wide(1))','v.q=v.q'),
 ('truncation','if v.negative: return 0-%as_i32(v.q.lo)','if v.negative: return as_i32(v.q.lo)'),
 ('small exponent','p.exponent< -38','p.exponent< -37'),
 ('large exponent','p.exponent>38 and raw!=0.0','p.exponent>37 and raw!=0.0'),
 ('node limit','depth==1 and n<=LA_CALC_NODES','depth==1 and n<LA_CALC_NODES'),
 ('clamp arity','powers.len!=3','powers.len!=2'),
 ('argument units','if powers[i]!=first:', 'if false:'),
 ('additive units','if a!=b:\n\t\t\t\tinfo.error=LA_CALC_TYPE','if false:\n\t\t\t\tinfo.error=LA_CALC_TYPE'),
 ('multiply power','info.power=a+b','info.power=a-b'),
 ('divide power','info.power=a-b','info.power=a+b'),
 ('strict insert','if length and info.power!=1:', 'if false:'),
 ('invalid expression','info.power==1 and not info.invalid','info.power==1'),
 ('select evaluator','table.compare=true','table.compare=false'),
 ('fold','value=la_lengths_px(la_calc_result(v.low))','value=la_lengths_px(0.0)'),
 ('min','if tag==1: return la_lengths_min','if tag==1: return la_lengths_max'),
 ('max','if tag==2: return la_lengths_max','if tag==2: return la_lengths_min'),
 ('clamp order','tag: 2, a: first, b: upper','tag: 1, a: first, b: upper'),
 ('add','if tag==4: return a+b','if tag==4: return a-b'),
 ('subtract','if tag==5: return a-b','if tag==5: return a+b'),
 ('product','if tag==6: return a*b','if tag==6: return a+b'),
 ('quotient','return a/b\n\nfn la_calc_single','return a*b\n\nfn la_calc_single'),
 ('comparison precision','let amount=px+((pct/hundred)*b)','let amount=px+((pct/hundred)*hundred)'),
 ('interval division','if tag==7 and b.low<=0.0','if false and b.low<=0.0'),
 ('upper bound','largest:, edit visits:).high','largest:, edit visits:).low'),
 ('indefinite basis','if not basis.present: return none\n\t\treturn la_length_pixels(lu_percent','if false: return none\n\t\treturn la_length_pixels(lu_percent'),
 ('nonfinite percentage','(word&0x7fffffff)>=0x7f800000','(word&0x7fffffff)>0x7f800000'),
 ('keyword diagnostic','diagnostic: LU_NEEDS_INTRINSIC','diagnostic: LU_NAN_INPUT'),
 ('cyclic edge','present: true, raw: 0)\n\tlet v=la_resolve_length','present: false, raw: 0)\n\tlet v=la_resolve_length'),
 ('signed edge','nonnegative and raw<0','raw<0'),
 ('nonnegative edge','nonnegative and raw<0','false'),
 ('trim','(trimmed&1)!=0','(trimmed&1)==0'),
 ('stretch floor','if raw<edges: raw=edges','if raw<edges: raw=0'),
 ('stretch basis','basis: inline_basis, table:', 'basis: basis, table:'),
 ('relative reversal','reversed or not near.present','not near.present'),
 ('relative basis','width=basis.second','width=basis.first'),
 ('alignment fallback','align_self: fallback','align_self: LA_ALIGN_SELF_AUTO'),
 ('axis choice','if axis==0: return justify','if axis!=0: return justify'),
 ('keyword spelling','b"min-content"','b"minContent"'),
 ('intrinsic','keyword<=LA_SIZE_KEYWORD_FIT_CONTENT','keyword<LA_SIZE_KEYWORD_FIT_CONTENT'),
 ('fit','if raw<sizes.min_content:','if false:'),
 ('tab default','spaces: 8.0','spaces: 4.0'),
 ('indent default','amount: la_host_px(0)','amount: la_host_px(1)'),
 ('equality','x.indent.hanging!=y.indent.hanging','false'),
 ('transform','or t.full_size_kana','or false'),
 ('rtl indent','measured or rtl','measured'),
 ('measured tabs','if measured: return LA_LENGTHS_TAB','if false: return LA_LENGTHS_TAB'),
 ('tab length','p.tab_size.length<0','p.tab_size.length<=0'),
 ('height conflict','measured or has_height or','measured or false or'),
 ('indent missing ID','value.word>=table.count','value.word>table.count'),
 ('negative height','if used.raw<0:', 'if false:'),
 ('invalid number','if number and la_lengths_bad_number','if not number and la_lengths_bad_number'),
 ('inherited number','props.has_line_height_number=number','props.has_line_height_number=false'),
 ('height scaling','f32_to_f64(style.properties.line_height_number)*','1.0*'),
 ('font rounding','y: 0))), mode: LU_NEAREST','y: 0))), mode: LU_TRUNC'),
]

seeds.extend([
    ('extreme signed difference','as_u32(lu_mag(as_i64(p.exponent-%exponent)))','as_u32(p.exponent-%exponent)'),
    ('no_std power base','base_m_pow(x: 10.0', 'base_m_pow(x: 11.0'),
    ('subnormal scale','as_u32(k+1077)','as_u32(k+1076)'),
    ('root request basis','raw: a.basis','raw: 0'),
    ('root reply slot','if ready==7: replies.max_inline=v','if ready==7: replies.max_block=v'),
    ('published ID','error: 0, id:)\n\nfn la_calc_table_insert_length','error: 0, id: 0)\n\nfn la_calc_table_insert_length'),
    ('zero edge trim','(trimmed&8)!=0','(trimmed&8)==0'),
    ('binary error order','if n>129:', 'if n>64:'),
    ('comparison sign','let px=f64_to_f32(term.px)','let px=f64_to_f32(-term.px)'),
    ('shared projection','return shared.values\n\nfn la_shared_text_properties_debug_fmt','return la_text_properties_default()\n\nfn la_shared_text_properties_debug_fmt'),
    ('debug projection','return shared.values\n\nfn la_lengths_equal','return la_text_properties_default()\n\nfn la_lengths_equal'),
])

seeds.extend([
    ('unsigned low word','v.lo<LU_SIGN: return i64_to_f64','v.lo<=LU_SIGN: return i64_to_f64'),
    ('min signed zero', 'base_fmin(x: f64_to_bits(a), y: f64_to_bits(b))', 'base_fmin(x: f64_to_bits(b), y: f64_to_bits(a))'),
    ('max signed zero', 'base_fmax(x: f64_to_bits(a), y: f64_to_bits(b))', 'base_fmax(x: f64_to_bits(b), y: f64_to_bits(a))'),
    ('zero endpoint', 'b.low<=0.0 and b.high>=0.0', 'b.low<0.0 and b.high>=0.0'),
    ('negative rescaling', 'or c< -922337203685477580', 'or c<= -922337203685477580'),
    ('trim bottom', '(trimmed&4)!=0', 'false'),
])

private=[
    ('binary loan limit','if n>129: return info','if false: return info'),
    ('either NaN','if a!=a or b!=b: return f64_from_bits','if a!=a and b!=b: return f64_from_bits'),
    ('missing ID payload','diagnostic: LA_LENGTHS_BAD_ID, present: false','diagnostic: LA_LENGTHS_BAD_ID, present: true'),
    ('exact output capacity', 'n>pairs.len/2: return LU_INVALID_BUFFER', 'n>=pairs.len/2: return LU_INVALID_BUFFER'),
    ('precision counters', 'fraction>2147483647 or trailing>2147483647', 'false'),
    ('terminal request', 'request==0 or request==9', 'request==0 and request==9'),
    ('capacity refusal','if info.nodes>limit-id: return LaCalcResult(error: LA_CALC_FULL','if info.nodes>limit-id: return LaCalcResult(error: LA_CALC_TYPE'),
    ('short output','n>pairs.len/2: return LU_INVALID_BUFFER','n>pairs.len/2: return LU_NAN_INPUT'),
    ('retry state','if info.nodes>limit-id: return','if info.nodes>limit-id: table.compare=true\n\t\t\t\tif info.nodes>limit-id: return'),
]


def reject(source,laser,out):
    from concurrent.futures import ThreadPoolExecutor
    import json
    def trial(item):
        i,(name,old,new)=item
        assert source.count(old)==1,(name,source.count(old))
        folder=out/f'mutation{i}'
        folder.mkdir(exist_ok=True)
        path=folder/'changed.lsrk'
        text=source.replace(old,new)
        if i>=len(seeds):
            path.write_text(text+Path('oracle/private.lsrk').read_text())
            p=subprocess.run([laser,'test',path,'--json'],capture_output=True,text=True)
            data=json.loads(p.stdout)
            assert p.returncode and data['failed']>0,(name,data)
            return name,dict(private_failures=data['failed'])
        path.write_text(text)
        wasm=folder/'changed.wasm'
        subprocess.run([laser,'build',path,'--release','--lean','--target=wasm32','-o',wasm],
                       check=True,stdout=subprocess.PIPE)
        p=subprocess.run(['node','oracle/wasm.mjs',wasm,out/'vectors.bin'],capture_output=True,text=True)
        mismatch=re.search(r'mismatch (\d+)',p.stdout)
        if p.returncode!=1 or not mismatch:
            print('SURVIVED',name,p.stderr[:300],flush=True)
            return name,None
        print('refused',name,mismatch[1],flush=True)
        return name,dict(vector=int(mismatch[1]))
    with ThreadPoolExecutor(max_workers=2) as pool:
        results=dict(pool.map(trial,enumerate(seeds+private)))
    assert len(results)==len(seeds+private) and all(results.values()),results
    return results
