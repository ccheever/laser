    /// Check a code range through the generated K validator.
    pub fn check_code(&self,c:Code)->Result<(),CodeError>{
        self.check_code_admitted::<{table_id::ALL_MASK}>(c)
    }
    fn check_code_admitted<const ADMITTED:u128>(&self,c:Code)->Result<(),CodeError>{
        let mut lengths=[0;61];
        lengths[0]=self.types.len().try_into().unwrap();
        lengths[6]=self.slots.len().try_into().unwrap();
        lengths[7]=self.derives.len().try_into().unwrap();
        lengths[8]=self.resources.len().try_into().unwrap();
        lengths[9]=self.mutations.len().try_into().unwrap();
        lengths[60]=self.strings.len().try_into().unwrap();
        let pages=crate::bytecode::pages(self);
        let mut output=[0;3];
        let tag=plan_code_k::plan_code_validate(&self.code,c.offset,c.len,ADMITTED as u64,(ADMITTED>>64) as u64,&lengths,&pages,&mut output).unwrap();
        let [at,name,index]=output;
        let pc=at as usize;
        Err(match tag{
            0=>return Ok(()),
            1=>CodeError::Empty,
            2=>CodeError::Truncated{pc},
            3=>CodeError::UnknownOpcode{pc,byte:index as _},
            4=>CodeError::NonFinite{pc},
            5=>CodeError::BadIndex{pc,table:match name{
                0=>"types",6=>"slots",7=>"derives",8=>"resources",9=>"mutations",
                59=>"resource_pages",60=>"strings",_=>unreachable!()
            },index},
            6=>CodeError::BadEnum{pc,name:"Stdlib",value:index as _},
            7=>CodeError::NoReturn,
            8=>CodeError::BadJump{pc,target:index},
            _=>panic!("K validator refused storage")
        })
    }
