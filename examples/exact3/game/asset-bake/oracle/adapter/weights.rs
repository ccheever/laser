                let first=(weights.len()/5) as u32;
                let mut at=[0;2];
                let local=&refs[starts[skin]as usize..starts[skin+1]as usize];
                let start=weights.len();
                loop{
                    let c=ab_bridge::ab_influences(&ja.d,&wa.d,bin,local,vertices as u32,&mut at,&mut weights[start..]).unwrap();
                    let location=format!("{context}.vertices[{}]",at[0]);
                    let msg=crate::gltf_document::MESSAGES;
                    match c{
                        0=>break,
                        254=>weights.resize(start+at[0]as usize,0),
                        1=>return Err(no("A-model-influences",&context,"use matching VEC4 joint and weight accessors")),
                        2=>return Err(no("A-model-joint",&format!("{location}.JOINTS_0[{}]",at[1]),"joint index is past its skin")),
                        3=>return Err(no("A-model-weights",&location,"weights must be finite, nonnegative and have a positive sum")),
                        c if c>=200=>return Err(no("A-model-weights",&location,msg[(c-200)as usize])),
                        c=>return Err(no("A-model-joint",&location,msg[(c-100)as usize])),
                    }
                }
