from pathlib import Path
def install(apple, adapter):
    cases = (apple/'src/tests.rs').read_text()
    page = cases.split('fn a_page_table_does_not_require_list_seek()',1)[1].split('r#"',1)[1].split('"#',1)[0]
    fixture = (apple/'tests/swift_reader.rs').read_text().split('fn tables(',1)[1].split('#[test]',1)[0]
    for name, data in [('page',page),('fixture','pub fn tables('+fixture),
                       ('columns',(adapter/'tables.rs').read_text())]:
        p = apple/f'examples/{name}.inc'
        if not p.exists() or p.read_text()!=data:
            p.write_text(data)
