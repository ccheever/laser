"""Small independent contract programs consumed by the stock walker."""
def programs():
    for path in ('assets/a.svg','assets/','assets/z','assets/x?dark','/assets/x#view','https://example.test/assets/x','assets/ÄBC.png','assets/a/b.svg'):
        for expr in ('src','src.toLowerCase()', 'src.toUpperCase()', 'flag ? src : "assets/else.svg"',
                     '`${src}?v=${v}`', '`${src}${v}`', 'picked'):
            yield f'''component App:
  state src = "{path}"
  state flag = false
  state v = 2
  derive picked = flag ? src : "assets/other.svg"
  view:
    image {expr} alt="pic" width=32 height=32
'''
    for prop in ['a','b','c']:
        for transform in ['', '.toLowerCase()', '.toUpperCase()']:
            yield f'''type Row = {{ a: string, b: string, c: string }}
component App:
  state rows: Row[] = [Row(a="assets/A", b="assets/B", c="assets/C"), Row(a="assets/X", b="assets/Y", c="assets/Z")]
  view:
    column:
      for r in rows key=r.a:
        image r.{prop}{transform} alt=r.b width=4 height=4
'''
