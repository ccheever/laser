            let a=refs::tape(&theirs);
            let fresh_tape=refs::tape(&ours);
            let mut left=vec![0;256];
            let mut right=vec![0;256];
            let mut error=[0;256];
            loop{
                let n=laser_forma::forma_export_explicit(&a,&fresh_tape,&mut left,&mut right,&mut error).unwrap();
                if n==0{break}
                if n!=u32::MAX{return Err(refuse(String::from_utf8(error[..n as usize].to_vec()).unwrap()))}
                left.resize(left.len()*2,0);right.resize(right.len()*2,0)
            }
