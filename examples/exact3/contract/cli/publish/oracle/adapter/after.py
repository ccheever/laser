"""Test-only controls. Run K, discard its answer, and return pinned Rust."""
import os
from pathlib import Path
from .trace import entries

def inject(src,files):
    # Load originals only into this separate observation build. The auth
    # callback uses the adapted source lease in this build.
    modules=[]
    for module in entries:
        ref=(Path(os.environ['RUST_TREE'])/'contract/cli/src'/(module+'.rs')).read_text()
        ref=ref.split('#[cfg(test)]')[0]
        if module=='reach':
            assert ref.count('\n        sources,')==1
            ref=ref.replace('\n        sources,','\n        &crate::reach::SourceLease::new(sources),')
        path=src/('reference_'+module+'.rs')
        path.write_text(ref)
        modules.append('mod reference_'+module+';')
    lib=files['lib']
    lib.write_text(lib.read_text()+'\n'+'\n'.join(modules)+'\n')
    for module,guards in entries.items():
        code=files[module].read_text()
        for name,i in guards.items():
            start=code.index(';',code.index(f'let _proof=cli_k::observe({i},"{name}")'))+1
            # Surface operations are read-only. For the two effectful
            # drivers stop after the first real K request, before doing I/O
            # or changing the Plan. Only Rust performs the effects.
            call=''
            if module=='surface':
                args={'arguments':'app_root','keys':'app_root','newer_rust':'root',
                      'newer_rust_than':'root,decl','shape':'plan'}[name]
                point=code.index('_proof.answered(answer)',start)
            elif module=='publication':
                point=start
                args='output,plan,publication'
                optional='true' if name=='publish_plan' else 'plan.is_some()'
                call=f"""
                let publication: Vec<_>=publication.into_iter().collect();
                let has_plan={optional};
                let mut flags=vec![0;publication.len()+usize::from(has_plan)];
                assert_eq!(cli_k::cli_store_step(true,false,has_plan,std::process::id(),1,
                    publication.len() as u32,0,&[],&[0;9],&mut [0;12],&mut flags,
                    &mut [0;9],&mut [0;10]).unwrap(),4);
                """
            else:
                point=start
                args='path,root,file,plan,manifest,sources'
                call="""
                cli_k::cli_reach_next(&mut [0;4],manifest.declared,plan.app_id.as_bytes(),
                    manifest.id.as_bytes(),manifest.json.to_string().as_bytes(),false,&[]).unwrap();
                """
            branch=f"""
            if std::env::var("RUST_AFTER").as_deref()==Ok("{name}") {{
                {call}
                assert!(_proof.called());
                return crate::reference_{module}::{name}({args});
            }}
            """
            if name in ('arguments','keys'):
                code=code[:point]+branch+code[point:]
                branch=f'\nif std::env::var("RUST_ANSWER").as_deref()==Ok("{name}"){{return crate::reference_surface::{name}(app_root);}}\n'
                point=start
            code=code[:point]+branch+code[point:]
        files[module].write_text(code)
