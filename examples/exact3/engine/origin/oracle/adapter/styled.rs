use super::*;
use exact_core_engine::HostInputs;
use exact_core_plan::{Links, StyleColumn};

impl Collecting {
    pub fn from_styled_selected(envelope:&[u8],session:u64,platform:Box<dyn StyledPlatform>,
        viewport:Viewport,links:Links,collection:CollectionLinks,origin:Origin)->Result<Self,String>{
        Self::style_drive(1,Some((collection,envelope)),None,session,platform,viewport,Some(links),origin)
    }

    pub fn from_styled_selection(selection:SelectedCollection,session:u64,platform:Box<dyn StyledPlatform>,
        viewport:Viewport,links:Links,origin:Origin)->Result<Self,String>{
        Self::style_drive(2,None,Some(selection),session,platform,viewport,Some(links),origin)
    }

    #[cfg(not(exact_core_product))]
    pub fn from_styled_dynamic(selection:SelectedCollection,session:u64,platform:Box<dyn StyledPlatform>,
        viewport:Viewport,origin:Origin)->Result<Self,String>{
        Self::style_drive(3,None,Some(selection),session,platform,viewport,None,origin)
    }

    fn style_drive(route:u32, input:Option<(CollectionLinks,&[u8])>,mut selection:Option<SelectedCollection>,
        session:u64,platform:Box<dyn StyledPlatform>,viewport:Viewport,links:Option<Links>,origin:Origin)
        ->Result<Self,String>{
        let mut plan=None;
        let mut error=None;
        let mut engine=None;
        let mut phase=0;
        let mut seed=Some(origin);
        let mut platform=Some(platform);
        loop {
            phase=k::eo_style_open(route,phase,error.is_none()).unwrap();
            match phase {
                1=>{let (reader,bytes)=input.unwrap();
                    match reader.decode(bytes,Admission::Open){
                        Ok(p)=>plan=Some(p),Err(e)=>error=Some(e.to_string()),
                    }},
                2=>match input.unwrap().0.select(plan.take().unwrap()){
                    Ok(s)=>selection=Some(s),Err(e)=>error=Some(e),
                },
                3=>{
                    let platform=platform.take().unwrap();
                    let result=Self::opened_selected(selection.take().unwrap(),session,viewport,
                        seed.take().unwrap(),|plan,opened|{
                            let sites=&opened.declaration().sites;
                            let configured=links.as_ref().and_then(|l|l.style_column);
                            let mut checked=0;
                            let mut failure=None;
                            loop {
                                let request=k::eo_style_host(links.is_none(),configured.is_some(),
                                    sites.len() as u64,checked,failure.is_none()).unwrap();
                                match request {
                                    0x8000000000000003=>return Err(failure.unwrap()),
                                    #[cfg(not(exact_core_product))]
                                    0x8000000000000002=>return CoreEngine::new_origin(plan,session,
                                        HostInputs{viewport,platform,column:StyleColumn::Web},
                                        opened.needs_account_classification()),
                                    0x8000000000000000|0x8000000000000001=>{
                                        let column=match request {0x8000000000000000=>StyleColumn::Web,_=>configured.unwrap()};
                                        return CoreEngine::selected(plan,session,HostInputs{viewport,platform,column},links.unwrap())
                                    },
                                    index=>{
                                        checked=index;
                                        failure=links.as_ref().unwrap().check_code(&plan,sites[checked as usize-1].argument).err();
                                    }
                                }
                            }
                        });
                    match result { Ok(value)=>engine=Some(value),Err(e)=>error=Some(e) }
                },
                4=>return Ok(engine.unwrap()),
                5=>return Err(error.unwrap()),
                _=>unreachable!(),
            }
        }
    }
}

#[cfg(test)]
#[path = "styled_tests.rs"]
mod tests;
