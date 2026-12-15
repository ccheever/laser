#[cfg(test)]
pub(super) fn graph_vectors()->Vec<(Vec<u8>,u8,Vec<u8>)>{
    use super::bridge::field;
    let mut result=vec![];
    let mut graph=Graph::default();
    for path in ["/z/Tiles.framework","/b/Map.framework","/z/A.framework","/c/mAP.framework","/z/A_.framework","/a/B.framework"]{
        let mut data=vec![];
        field(&mut data,path);
        for p in graph.frameworks.values(){field(&mut data,p.to_str().unwrap());}
        let duplicate=unique(&mut graph.frameworks,Path::new(path),"framework").is_err();
        let mut paths=vec![];
        for p in graph.frameworks.values(){field(&mut paths,p.to_str().unwrap());}
        result.push((data,duplicate as u8,paths.clone()));
        let mut args=vec![];
        graph.oracle_link(&mut args);
        let mut out=vec![];
        for v in args {field(&mut out,&v);}
        result.push((paths,2,out));
    }
    result
}
