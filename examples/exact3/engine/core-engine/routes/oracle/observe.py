from pathlib import Path as P

def probes(src):
    tests=(src/'routing_tests.rs').read_text()
    constants='\n'.join(line for line in tests.splitlines() if line.startswith(('const TYPED:', 'const UNROUTED:')))
    start=tests.index('fn product<const SELECT:')
    return P('oracle/products.rs').read_text().replace('// FIXTURES',constants+'\n'+tests[start:tests.index('\n}',start)+2])

def dialog(code):
    start='        dialogs.pending.retain(|command| {'
    end='        });\n    }\n\n    /// Resolve and take'
    assert start in code and end in code
    code=code.replace(start,'''        let words=|cmds:&[DialogCommand]|cmds.iter().map(|c|((c.action as u64)<<32)|c.target as u64).collect::<Vec<_>>();
        let before=words(&dialogs.pending);
'''+start)
    return code.replace(end,'''        });
        routing::routes_trace(format!("dialogs [{:?},{before:?},{:?}]",dialogs.presented,words(&dialogs.pending)));
    }

    /// Resolve and take''')

def navigation(code):
    start=code.index('    fn navigates(&self) -> bool {')
    end=code.index('\n    }',start)
    head=code.index('{',start)+1
    return code[:head]+'''
        let answer=(||{'''+code[head:end]+'''
        })();
        #[cfg(exact_native)]
        let bar=(SELECT & exact_core_plan::NATIVE_BAR != 0,self.view.sites.navigation);
        #[cfg(not(exact_native))]
        let bar=(false,false);
        routing::routes_trace(format!("nav [{},{},{},{},{}]",bar.0 as u32,bar.1 as u32,
            ROUTES as u32,self.plan.router.is_some() as u32,answer as u32));
        answer'''+code[end:]

def projection(code):
    anchor='let Some((routes, value)) = route else {'
    assert code.count(anchor)==1
    return code.replace(anchor,anchor+'''
        routes_trace(format!("empty [{},0]",ROUTES as u32));''')
