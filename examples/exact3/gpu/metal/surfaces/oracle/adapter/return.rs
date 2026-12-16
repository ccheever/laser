                let link=matches!(self.pacing,pacing::Paced::Link(_));
                let source=self.drawable_loan().0;
                let mut held=None;
                let mut route=gm_view::gm_surfaces_return(link,false,false,source).unwrap();
                if route==1 {
                    held=self.held(Option::take).flatten();
                    route=gm_view::gm_surfaces_return(link,true,held.is_some(),source).unwrap();
                }
                match route {
                    0=>(),
                    2=>self.pacing.pacer().unwrap().shared.put_back(held.unwrap(),true),
                    3|4=>{
                        let old=std::mem::replace(&mut self.source,NextDrawable::DisplayLink(None));
                        if route==3 {
                            let NextDrawable::Paced(pending)=old else {unreachable!()};
                            self.pacing.pacer().unwrap().shared.put_back(pending,true);
                        }
                    }
                    _=>unreachable!()
                }
