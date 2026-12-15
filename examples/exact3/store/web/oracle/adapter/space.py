from pathlib import Path


def change_space(src,replace):
    path=src/"space.rs"
    text=path.read_text()
    text=text[:text.index("/// The host's allowance")]+Path(__file__).with_name("quota.rs").read_text()+"\n"+text[text.index("/// Whether an open keeps"):]
    text=replace(text,"present_length","""let result=files.len(file);
        let status=match &result{Ok(_)=>0,Err(FileRefusal::NotFound)=>1,Err(_)=>2};
        match k::sw_space_length(status).unwrap(){
            0=>Ok(None),
            1=>Ok(result.ok()),
            _=>Err(file_error(result.unwrap_err()))
        }""")
    path.write_text(text)
