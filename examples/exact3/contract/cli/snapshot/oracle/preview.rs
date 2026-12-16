include!("preview_fixture.rs");
mod cli_k{include!("abi/preview.rs");}
struct Tree {nodes:Vec<Node>,roots:Vec<usize>}
impl Tree {
    fn node(&self,id:usize)->Option<&Node>{self.nodes.get(id)}
    fn roots(&self)->Vec<usize>{self.roots.clone()}
}
struct Plan{snapshot_entry:String}
fn refusal(_:&str,s:String,_:())->String{s}
include!("preview_original.rs");

fn main(){
    let limit=std::env::args().nth(1).map(|s|s.parse::<usize>().unwrap());
    let mut seed=842u32;
    let mut next=||{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8)as usize};
    let plan=Plan{snapshot_entry:"Card 名".into()};
    let all=NodeType::ALL;
    for i in 0..limit.unwrap_or(38){
        let n=if i==37{14}else if limit.is_none(){i%6}else{next()%15};
        let mut tree=Tree{nodes:vec![],roots:vec![]};
        let mut parents=Vec::new();
        for j in 0..n{
            while !parents.is_empty() && (i==37||next()%3==0){parents.pop();}
            if let Some(&p)=parents.last(){let parent:&mut Node=&mut tree.nodes[p];parent.children.push(j);}
            else{tree.roots.push(j);}
            parents.push(j);
            let node_type=if i==1||i==37 {NodeType::Text}else{match next()%6{
                0=>all[next()%all.len()],1=>NodeType::Pressable,2=>NodeType::Image,3=>NodeType::Text,_=>NodeType::View,
            }};
            let display=if i!=1 && i!=37 && next()%6==0{Display::None}else{Display::Flex};
            let props=Props(if next()%4==0{"progress"}else{""},["","main","section","other","名"][next()%5]);
            tree.nodes.push(Node{node_type,style:Style{display},props,children:vec![]});
        }
        let mut nodes=Vec::new();
        let mut text=Vec::new();
        for node in &tree.nodes{
            nodes.extend([node.children.len() as u32,node.node_type as u32,u32::from(node.style.display==Display::None)]);
            for s in [node.props.0,node.props.1]{text.extend(s.as_bytes());nodes.push(text.len()as u32);}
        }
        let index=i%3;
        let failed=i%11==4;
        let want=original(&plan,&tree,index,failed).err().map(|e|e[0].clone()).unwrap_or_default();
        let mut dst=[0;512];
        let size=cli_k::cli_snapshot_preview(index as u32,plan.snapshot_entry.as_bytes(),failed,b"Offline",&nodes,&text,&mut dst).unwrap();
        assert_eq!(&dst[..usize::try_from(size).unwrap()],want.as_bytes(),"{i}");
        let families=["systemSmall","accessoryInline","accessoryInlinex","accessoryInlin","accessoryInline","名"];
        let names=&families[next()%4..4+next()%3];
        let mut ends=vec![];
        let mut bytes=vec![];
        for s in names{bytes.extend(s.as_bytes());ends.push(bytes.len()as u32);}
        let index2=next()%5;
        let expected=proposal(names,index2);
        assert_eq!(cli_k::cli_snapshot_gallery(index2 as u32,&bytes,&ends).unwrap(),expected);
        if limit.is_none(){
            let hex=|s:&[u8]|s.iter().map(|x|format!("{x:02x}")).collect::<String>();
            let nums=|s:&[u32]|s.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
            println!("{index}\t{failed}\t{}\t{}\t{}\t{index2}\t{}\t{}\t{expected}",nums(&nodes),hex(&text),hex(want.as_bytes()),nums(&ends),hex(&bytes));
        }
    }
    if let Some(n)=limit{println!("{n}");}
}
