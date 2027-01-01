"""Would a merge by definitions (Unison's rule) have done better than git's merge by lines?

For every branch merge: the files that both sides changed since their common ancestor, cut into definitions,
and three rules on the same data:
  lines        git merge-tree, as recorded in merges.jsonl
  definitions  two changes conflict if both changed the same name in different ways; order never matters
  tokens       inside of a definition that both changed: a three-way merge of its tokens
"""
import subprocess, json, sys, collections, hashlib, threading, concurrent.futures as cf, os, difflib, re
import tree_sitter_rust, tree_sitter_swift, tree_sitter_javascript, tree_sitter_typescript, tree_sitter_kotlin
from tree_sitter import Language, Parser
G, MERGES, OUT = sys.argv[1:4]
LANG = {'.rs': Language(tree_sitter_rust.language()), '.swift': Language(tree_sitter_swift.language()),
        '.js': Language(tree_sitter_javascript.language()), '.mjs': Language(tree_sitter_javascript.language()),
        '.ts': Language(tree_sitter_typescript.language_typescript()), '.kt': Language(tree_sitter_kotlin.language())}
loc = threading.local()


def git(*a, text=True):
    return subprocess.run(['git', '-C', G] + list(a), capture_output=True, text=text, errors='replace' if text else None).stdout


def cat(oid):
    if not hasattr(loc, 'p'):
        loc.p = subprocess.Popen(['git', '-C', G, 'cat-file', '--batch'], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    loc.p.stdin.write(oid.encode() + b'\n')
    loc.p.stdin.flush()
    h = loc.p.stdout.readline().split()
    if len(h) < 3:
        return None
    d = loc.p.stdout.read(int(h[2]))
    loc.p.stdout.read(1)
    return d


def parser(ext):
    if not hasattr(loc, 'ps'):
        loc.ps = {}
    if ext not in loc.ps:
        loc.ps[ext] = Parser(LANG[ext])
    return loc.ps[ext]


# containers are opened, everything else at that level is one definition
BOX = {'impl_item', 'mod_item', 'trait_item', 'declaration_list', 'foreign_mod_item', 'source_file', 'program', 'class_body', 'class_declaration',
       'extension_declaration', 'protocol_declaration', 'protocol_body', 'class', 'interface_body', 'object_declaration', 'companion_object', 'enum_class_body',
       'export_statement', 'internal_module', 'statement_block_top'}
COMMENT = {'line_comment', 'block_comment', 'comment', 'multiline_comment', 'attribute_item', 'inner_attribute_item', 'shebang', 'shebang_line'}


def label(n, src):
    for f in ('name', 'type', 'pattern', 'declarator'):
        c = n.child_by_field_name(f)
        if c is not None:
            t = src[c.start_byte:c.end_byte].decode('utf8', 'replace')
            if f == 'type':
                tr = n.child_by_field_name('trait')
                t = (src[tr.start_byte:tr.end_byte].decode('utf8', 'replace') + ' for ' if tr is not None else '') + t
            return re.sub(r'\s+', ' ', t.split('=')[0])[:80]
    for c in n.named_children:
        if c.type in ('variable_declarator', 'simple_identifier', 'identifier', 'type_identifier', 'variable_declaration', 'pattern', 'user_type', 'function_value_parameters'):
            return re.sub(r'\s+', ' ', src[c.start_byte:c.end_byte].decode('utf8', 'replace').split('=')[0])[:80]
    return ''


CACHE = {}


def defs(oid, ext):
    if oid is None:
        return {}
    k = (oid, ext)
    if k in CACHE:
        return CACHE[k]
    src = cat(oid) or b''
    out = {}
    if len(src) < 700_000:
        root = parser(ext).parse(src).root_node

        def walk(n, path, depth):
            pend = []
            for c in n.children:
                if not c.is_named:
                    continue
                if c.type in COMMENT:
                    pend.append(src[c.start_byte:c.end_byte])
                    continue
                name = label(c, src)
                body = c.child_by_field_name('body')
                if c.type in BOX and depth < 6 and (body is not None or c.type in ('export_statement', 'declaration_list')):
                    inner = body if body is not None else c
                    walk(inner, path + (name,) if c.type != 'export_statement' else path, depth + 1)
                    head = src[c.start_byte:inner.start_byte] if body is not None else b''
                    put(out, path + ('head ' + name,), b'\n'.join(pend) + head)
                else:
                    text = src[c.start_byte:c.end_byte]
                    kind = c.type
                    if kind in ('use_declaration', 'import_statement', 'import_declaration', 'import_header', 'mod_item'):
                        put(out, path + (re.sub(rb'\s+', b' ', text).decode('utf8', 'replace'),), b'')
                    else:
                        put(out, path + (kind.split('_')[0] + ' ' + (name or re.sub(rb'\s+', b' ', text)[:60].decode('utf8', 'replace')),), b'\n'.join(pend) + b'\n' + text)
                pend = []
        walk(root, (), 0)
    CACHE[k] = out
    return out


def put(out, key, text):
    k = key
    i = 1
    while k in out:
        i += 1
        k = key + (f'#{i}',)
    out[k] = text


squeeze = lambda b: re.sub(rb'\s+', b' ', b or b'').strip()
TOK = re.compile(rb'[A-Za-z0-9_]+|\s+|[^\sA-Za-z0-9_]')
toks = lambda b: [t for t in TOK.findall(b or b'') if not t.isspace()]


def merge3(b, o, t):
    """is a three-way merge of token lists free of conflicts?"""
    def edits(x, y):
        return [(i1, i2, tuple(y[j1:j2])) for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, x, y, autojunk=False).get_opcodes() if tag != 'equal']
    if max(len(b), len(o), len(t)) > 6000:
        return None
    eo, et = edits(b, o), edits(b, t)
    for a1, a2, ra in eo:
        for c1, c2, rc in et:
            if (a1, a2, ra) == (c1, c2, rc):
                continue
            if a1 <= c2 and c1 <= a2:  # overlap or touch
                return False
    return True


def tree(c, paths):
    r = {}
    for l in git('ls-tree', '-r', c, '--', *paths).splitlines():
        m, p = l.split('\t', 1)
        r[p] = m.split()[2]
    return r


def one(m):
    b = git('merge-base', m['a'], m['b']).strip()
    if not b:
        return None
    fa = set(git('diff', '--name-only', '--no-renames', b, m['a']).splitlines())
    fb = set(git('diff', '--name-only', '--no-renames', b, m['b']).splitlines())
    both = sorted(fa & fb)
    res = dict(m=m['m'], prs=m['prs'], kind=m['kind'], t=m['t'], na=len(fa), nb=len(fb), both=len(both), text=len(m['files']), rows=[])
    code = [f for f in both if os.path.splitext(f)[1] in LANG][:400]
    if not code:
        return res
    T = [tree(c, code) for c in (b, m['a'], m['b'])]
    for f in code:
        ext = os.path.splitext(f)[1]
        ob, oo, ot = (x.get(f) for x in T)
        if oo == ot or oo == ob or ot == ob:
            continue
        B, O, D = defs(ob, ext), defs(oo, ext), defs(ot, ext)
        co = {k for k in set(B) | set(O) if squeeze(B.get(k)) != squeeze(O.get(k)) or (k in B) != (k in O)}
        ct = {k for k in set(B) | set(D) if squeeze(B.get(k)) != squeeze(D.get(k)) or (k in B) != (k in D)}
        hit = [k for k in co & ct if squeeze(O.get(k)) != squeeze(D.get(k)) or (k in O) != (k in D)]
        kinds = collections.Counter()
        names = []
        for k in hit:
            if k not in B:
                w = 'both add it differently'
            elif k not in O or k not in D:
                w = 'one side changes what the other removes or moves'
            else:
                x = merge3(toks(B[k]), toks(O[k]), toks(D[k]))
                w = 'both change it, tokens merge' if x else ('both change it, too long' if x is None else 'both change it, tokens conflict')
            kinds[w] += 1
            names.append([' / '.join(k)[:140], w])
        res['rows'].append(dict(file=f, git=f in m['files'], defs=len(hit), kinds=kinds, names=names[:12], co=len(co), ct=len(ct)))
    return res


if __name__ == '__main__':
    M = [json.loads(l) for l in open(MERGES)]
    part, parts = (int(x) for x in sys.argv[4].split('/'))
    M = [m for i, m in enumerate(M) if i % parts == part and 'a' in m]
    with cf.ThreadPoolExecutor(3) as ex, open(f'{OUT}.{part}', 'w') as f:
        for r in ex.map(one, M):
            if r:
                f.write(json.dumps(r) + '\n')
