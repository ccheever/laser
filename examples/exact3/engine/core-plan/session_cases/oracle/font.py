"""Replay the four closed-style plans using the published style and admission selectors."""
import re

from suite import HERE, literal

ROOT = HERE.parents[1]


def provider():
    def declaration(path, name):
        text = (ROOT/path).read_text()
        body, = re.findall(r'^pub fn ' + name + r'\([^\n]*(?:\n\t[^\n]*)*', text, re.M)
        return body

    bound = (ROOT/'shared/bound.lsrk').read_text()
    return '\n'.join([(ROOT/'shared/bound_types.lsrk').read_text(),
                      bound[bound.index('sum CpStyleTarget:'):bound.index('// Used at mount')],
                      declaration('styles/computed.lsrk', 'cp_bind_selected_style'),
                      declaration('styles/computed.lsrk', 'cp_guard_calls'),
                      declaration('styles/translate.lsrk', 'cp_names_text_style'),
                      declaration('admission/instructions.lsrk', 'cp_admission_binding_gap')])


def tests(text):
    out = []
    for i, line in enumerate(text.splitlines()):
        _, missing, calls, named, select, product, binder, mask, flag, raw = line.split('\t')
        rows = [row.split(',') for row in raw.split(';')]
        def column(j):
            return literal(bytes(int(row[j]) for row in rows))

        out.extend([f'pub fn test_cp_session_cases_font_{i}() -> bool:', '\tfacets no_gc, fuel',
                    f'\tlet style={column(0)}', f'\tlet font={column(1)}', f'\tlet fixed={column(2)}',
                    f'\tlet closed={column(3)}', f'\tlet guarded={column(4)}', f'\tlet parsed={column(5)}',
                    f'\tlet direct={column(6)}', f'\tlet linked={binder}',
                    f'\tif cp_guard_calls(style:, closed:, guarded:, flag: {flag})!={calls}: return false',
                    '\tvar seen=false', '\tvar gaps:u32=0', '\tfor j in 0..<style.len:',
                    '\t\tvar alternatives=false'])
        for j, row in enumerate(rows):
            if row[7]:
                out.extend([f'\t\tif j=={j}:', f'\t\t\tlet names={literal(bytes(map(int,row[7])))}',
                            '\t\t\tfor k in 0..<names.len:', '\t\t\t\tif names[k]!=0: alternatives=true'])
        out.extend(['\t\tlet scalar=fixed[j]!=0', '\t\tvar tag:u32=0',
                    '\t\tif parsed[j]!=0: tag=3',
                    '\t\tif cp_names_text_style(font: font[j]!=0, literal: scalar, tag:, named: direct[j]!=0, linked:, alternatives:): seen=true',
                    '\t\tif style[j]==0: continue',
                    f'\t\tlet request=cp_bind_selected_style(binding: j, kind: 1, enabled: ({select}&{mask})!=0, literal: scalar, linked:, prepared: guarded[j]!=0)',
                    '\t\tif request==9:',
                    f'\t\t\tif cp_admission_binding_gap(select: {select}, product: {product}, paint: false, painter: false, binder: linked, closed: closed[j]!=0)!=0: return false',
                    '\t\t\tgaps+=1',
                    '\t\telse:',
                    '\t\t\tif scalar and request!=0: return false',
                    '\t\t\tif not scalar and request!=3: return false',
                    f'\treturn seen=={named} and gaps=={missing}'])
    return '\n'.join(out) + '\n'


EDITS = [
    ('guard_calls', 'guarded[i]==1: return flag', 'guarded[i]==0: return flag'),
    ('named_alternative', 'return linked and alternatives', 'return linked or alternatives'),
    ('style_reply', 'if prepared: call.request=3', 'if not prepared: call.request=3'),
    ('missing_style', 'or not product: return 0', 'or not product: return 1'),
]
