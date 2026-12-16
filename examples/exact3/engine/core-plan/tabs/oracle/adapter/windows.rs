use super::*;
use crate::state::Windows;

#[derive(Clone,Copy)]
pub(super) enum WindowFacts<'a> {
    Pass { candidates: &'a CandidateFacts<'a>, windows: &'a Windows },
    Hook(&'a (dyn Sole+'a)),
}
pub(crate) type CandidateFacts<'a> = BTreeMap<&'a str,Vec<&'a Facts>>;

impl<'a> WindowFacts<'a> {
    pub(super) fn at(self,path:&str)->Option<Vec<&'a Facts>> {
        let keys=match self {
            Self::Pass{candidates,..} => bridge::paths(candidates,path),
            Self::Hook(_) => Vec::new(),
        };
        let which=abi::cp_tabs_window_at(matches!(self,Self::Hook(_)),1,&keys).unwrap();
        match (which,self) {
            (0,Self::Hook(hook)) => Some(hook.window_facts(path)?.into_iter()
                .map(|v|v.downcast_ref::<Facts>().expect("window panel facts")).collect()),
            (1,Self::Pass{windows,..}) => windows.row_panel_facts(path),
            (i,Self::Pass{candidates,..}) if i>=2 => candidates.values().nth(i as usize-2).cloned(),
            _ => unreachable!(),
        }
    }
}

pub(crate) fn kept_window(program:&dyn Any,node:&str,rows:Vec<&Facts>) {
    let tabbed=program.downcast_ref::<Tabbed>();
    let sizes:Vec<_>=rows.iter().map(|r|u32::try_from(r.waiting.len()).unwrap()).collect();
    let mut pairs=vec![0;2*sizes.iter().map(|&n|n as usize).sum::<usize>()];
    let n=abi::cp_tabs_kept_window(tabbed.is_some(),collecting_rows(program),&sizes,&mut pairs).unwrap();
    if n!=0 {
        let waiting=pairs[..n as usize*2].chunks_exact(2)
            .map(|v|rows[v[0] as usize].waiting[v[1] as usize].clone()).collect();
        let mut seen=tabbed.unwrap().seen.borrow_mut();
        seen.as_mut().unwrap().push((node.to_owned(),String::new(),Facts{waiting,..Facts::default()}));
    }
}

#[derive(Clone,Copy)]
pub(crate) struct WindowLink(pub(crate) SelectWindow);

#[derive(Clone,Copy)]
pub(crate) struct WindowSelection<'a> {
    pub program: &'a dyn Any,
    pub plan: &'a Plan,
    pub windows: &'a Windows,
    pub kept: Option<&'a dyn Any>,
    pub patch: Option<&'a dyn Any>,
    pub outer: Option<&'a Facts>,
}

type SelectWindow=fn(WindowSelection<'_>,&mut dyn Scope,&CandidateFacts<'_>)
    ->Result<(Vec<String>,BTreeSet<usize>),Trap>;

pub(super) fn window_selection(at:WindowSelection<'_>,scope:&mut dyn Scope,candidates:&CandidateFacts<'_>)
    ->Result<(Vec<String>,BTreeSet<usize>),Trap>{
    let tab=crate::lists::cells::authored(at.program).downcast_ref::<Tabbed>();
    let rows=at.kept.and_then(|v|v.downcast_ref::<TabRows>());
    let patch=at.patch.and_then(|v|v.downcast_ref::<TabPatch>());
    let replace=patch.and_then(|p|p.replacement_facts.as_ref());
    let source=abi::cp_tabs_window_selection(tab.is_some(),candidates.contains_key(""),
        rows.is_some(),patch.is_some(),replace.is_some(),at.outer.is_some(),at.windows.panels.is_some()).unwrap();
    let fresh=BTreeMap::new();
    let mut blocks=match source {
        0=>return Err(Trap::Malformed{pc:0}),
        1=>Blocks::default(),
        2=>Blocks{top:vec![at.windows.panels.as_ref().unwrap()],..Blocks::default()},
        3=>Blocks{top:vec![at.outer.unwrap()],..Blocks::default()},
        4=>rows.unwrap().blocks(&fresh,None),
        5=>rows.unwrap().blocks(&patch.unwrap().facts,Some(patch.unwrap().rows.as_ref())),
        6=>rows.unwrap().blocks(replace.unwrap(),Some(patch.unwrap().rows.as_ref())),
        7=>Blocks{top:candidates[""].clone(),..Blocks::default()},
        _=>unreachable!(),
    };
    blocks.windows=Some(WindowFacts::Pass{candidates,windows:at.windows});
    let (tree,read)=tab.unwrap().tree(at.plan,scope,&blocks,&BTreeSet::new())?;
    Ok((tree.to_open(),read))
}
