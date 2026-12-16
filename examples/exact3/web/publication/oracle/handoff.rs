
struct Census { embed: Option<EmbedBuild>, ink_order: &'static str, app_id: Option<String> }
struct Options { fragment: Option<String> }

fn main() {
    for i in 0u32..1_000_000 {
        let s=format!("{i:x}{}", ["é","\"<&'","🌉","\0","\n","</style>","\\"," "][(i%8) as usize]);
        let mut page=Page::default();
        page.head.title=(i&1!=0).then(||if i%7==0 { String::new() } else {s.clone()});
        page.head.description=(i&2!=0).then(||s.clone());
        page.request_head.preconnect=s.clone();
        page.host_head=s.clone();
        if i&4!=0 { page.request_head.html="<launch>".into(); }
        if i&8!=0 { page.root_mode=s.clone(); }
        if i&16!=0 { page.shape_data=format!("<s>{s}</script>"); }
        if i&32!=0 { page.activation=format!("<script>(()=>{{{s}}})();</script>"); }
        page.html=format!("{s}{}{}",page.shape_data,page.activation);
        page.press_haptic=i&64!=0;
        page.hero_preloads=vec![s.clone();(i%4) as usize];
        let plan=Plan{router:(i&1!=0).then_some(()),routes:vec![Route{name:"é",pattern:"/",parent:None}]};
        let options=Options{fragment:(i%3==1).then(||"app".to_owned())};
        let census=Census{embed:(i%3==2).then(||EmbedBuild{
            history:[HistoryMode::Document,HistoryMode::Memory,HistoryMode::Hash][(i/3%3) as usize],
            custom_element:(i&2!=0).then(||"x-tag".to_owned())}),ink_order:"<order>",
            app_id:(i&8!=0).then(||s.clone())};
        let (title,lang,viewport_meta)=("A & B",s.as_str(),",app");
        let viewport=if i&128!=0 {"<paint>"} else {""};
        let editable_sheet=i&256!=0;
        let scheme=(i&512!=0).then_some("dark");
        let mode_css=if i&4!=0 {"body{}"} else {""};
        let (root_css,layout_css)=(s.clone(),s.clone());
        let actual=page_bytes(&plan,&page,title,lang,census.ink_order,&root_css,viewport_meta,
            viewport,editable_sheet,options.fragment.as_deref(),scheme,mode_css,&layout_css,
            census.embed.as_ref(),census.app_id.as_deref());
        /* stock page */
        assert_eq!(actual,html,"page {i}");
    }
    println!("{}",1_000_000);
}
