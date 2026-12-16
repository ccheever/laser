"""Harvest complete authored inputs and supplement them with composed cases."""
import json,re
def programs(tree):
    values=set()
    for p in sorted((tree/'contract/lower/tests').rglob('*.rs')):
        for x in re.findall('r#"([^#]*?)"#',p.read_text(),re.S):
            if 'component App' in x: values.add(x)
    cli=tree/'contract/cli/tests/it'
    launch=(cli/'launch_identity.rs').read_text()
    fmt=json.loads(re.search(r'format!\(("type Time .*?")\)',launch)[1])
    for x in re.findall(r'"(library\((?:\\.|[^"\\])*?\))"',launch):
        values.add(fmt.replace('{{','{').replace('}}','}').replace('{call}',json.loads('"'+x+'"')))
    for arms in ['if show\n{a}    else\n{b}','if show\n{a}    if !show\n{b}']:
        for reduced in [False,True]:
            a='      column\n        text "A" role="heading"\n        button "B" press=flip\n        input\n'
            b=a.replace('"A"','"Other"')
            if reduced:b=b.replace('        input\n','')
            values.add('component App\n  state show = true\n  action flip\n    show = !show\n  view\n    '+arms.format(a=a,b=b))
    route='routes nav\n  home "/"\n    other "/other"\ncomponent App\n  action goThere\n    nav = %s\n  view\n    main navigationKey=`${top(nav).id}`\n      for e in stack(nav) key=e.id\n        if e.name == "home"\n          column navigationKey=`${e.id}`\n            button "Continue" press=goThere\n'
    for value in ['replace(nav, "/other")','replace(nav, "/")','replace(nav, path("other"))','select(push(nav, "/other"), "home")','select(go(nav, "/other"), "home")']:
        values.add(route%value)
    for attr in ['display="none"','visibility="hidden"','opacity=0.49','opacity=0.5','pointer-events="none"']:
        values.add((route%'replace(nav, "/other")').replace("press=goThere","press=goThere "+attr))
    def arm(condition,heading):
        content='      text "small"\n' if not heading else f'      column\n        text "{heading}" role="heading"\n        button "Go" press=flip\n        input\n'
        return f'    if {condition}\n'+content
    app='component App\n  state page = "A"\n  state step = "one"\n  state first = true\n  state second = false\n  state third = true\n  action flip\n    first = !first\n    page = "B"\n    step = "two"\n  view\n'
    for tests in [
        [('page == "A"','A'),('page == "B"','B')],
        [('first == second','A'),('first == third','B')],
        [('page == "A"',''),('step == "one"','One'),('step == "two"','Two'),('page == "B"',''),('page == "C"','C'),('!(page == "C")','D')],
    ]:
        values.add(app+''.join(arm(*test) for test in tests))
    # Do not rediscover a swap inside an already consumed sibling.
    first=arm('page == "A"','A')
    second=arm('page == "B"','B')
    nested=('      if first\n        column\n          text "C" role="heading"\n'
            '          button "Go" press=flip\n          input\n      else\n'
            '        column\n          text "D" role="heading"\n          button "Go" press=flip\n          input\n')
    values.add(app+first+second+nested)
    values.add(app+second+nested)
    # A literal tag name inside a text expression is still just text.
    for title in ["button","plain"]:
        for count in [1,2]:
            def page(n):
                return (f'      column\n        text "{title}" role="heading"\n'
                        '        button "Go" press=flip\n'+('        input\n' if n==2 else ''))
            values.add(app+'    if first\n'+page(count)+'    else\n'+page(2))
    # The control moves first through two derives.
    derived=app.replace('  action flip','  derive flag = first\n  derive active = flag\n  action flip')
    values.add(derived+'    if active\n'+page(2)+'    else\n'+page(2))
    # A final else after a resource-dependent arm remains data-dependent.
    clock='type Time = {\n  epochAtZero: number,\n  seed: number,\n  utcOffset: number,\n}\n'
    timed=clock+app.replace('  action flip','  resource time = exactTime() as shape Time\n  action flip')
    for condition in ['time.seed > 0','second']:
        values.add(timed+'    if first\n'+page(2)+'    else\n      if '+condition+
                   '\n        text "loading"\n      else\n'+
                   ''.join('  '+line for line in page(2).splitlines(True)))
    return sorted(values)
