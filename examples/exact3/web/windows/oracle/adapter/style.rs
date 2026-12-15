            css.push_str(&crate::windows_k::bytes("choice",|dst|crate::windows_k::web_height_choice_declaration(choice as u32,held.as_bytes(),dst).unwrap()));
        }
        Ok(())
    }
    pub(crate) fn style(&self)->Result<String,String>{
        let mut rows=Vec::new();
        let mut text=Vec::new();
        for target in &self.targets{
            let site=&target.site;
            let choices=self.choices(target);
            let held=match choices.as_slice(){[only]=>held_transition(only)?,_=>String::new()};
            rows.extend([*site,choices.len() as u32,text.len() as u32,held.len() as u32]);
            text.extend_from_slice(held.as_bytes());
        }
        Ok(crate::windows_k::bytes("height_style",|dst|crate::windows_k::web_height_style(&rows,&text,dst).unwrap()))
    }
    pub(crate) fn script(&self,out:&mut String){
        let mut rows=Vec::new();
        for target in &self.targets{
            let site=&target.site;
            let choices=self.choices(target);
            for t in &choices{
                rows.extend([*site as u64,choices.len() as u64]);
                if let Some(height)=t.matching(Property::Height){
                    if let TimingFunction::Spring(c)=height.timing {
                        rows.extend([1,c.stiffness.to_bits(),c.damping.to_bits(),c.mass.to_bits(),height.delay.to_bits()]);
                        continue
                    }
                }
                rows.extend([0;5]);
            }
        }
        out.push_str(&crate::windows_k::bytes("height_script",|dst|crate::windows_k::web_height_script(&rows,dst).unwrap()))
    }
}
