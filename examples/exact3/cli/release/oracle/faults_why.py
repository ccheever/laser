from batch import refuse

def mutations(run,body,tests):
    seeds=[
      ('separator','root[end-1]==47','root[end-1]==46','revision_9'),
      ('trailing dot','end-start==1','end-start==2','revision_10'),
      ('parent','root.eq_at(start,b"..")','root.eq_at(start,b".x")','revision_13'),
      ('UTF-8','base_validate(s: name)!=','base_validate(s: name)==','revision_18'),
      ('installed first','if installed:','if not installed:','revision_8'),
      ('invalid pin','installed toolchain','bundled toolchain','revision_0'),
      ('file component','tail(as_u32(r>>32))','tail(0)','revision_19'),
      ('compiled revision','s: source)','s: data)','revision_23'),
      ('source presence','if compiled:','if not compiled:','revision_22'),
      ('executable read','reply==0: tag=3','reply==0: tag=2','revision_24'),
      ('read error','the toolchain revision: ','the toolchain: ','revision_43'),
      ('read detail','s: data)','s: source)','revision_43'),
      ('digest input','input: data','input: source','revision_35'),
      ('digest length','p=68','p=67','revision_41'),
      ('host subject','if host or property','if property','route_5'),
      ('property subject','if host or property','if host','route_6'),
      ('absolute','subject.len>=1','subject.len>1','route_4'),
      ('relative','subject.len>=2','subject.len>2','route_16'),
      ('parent path','subject.len>=3','subject.len>3','route_20'),
      ('app file','app.contract','app.json','route_24'),
      ('refusal text','msg: answer','msg: subject','answer_1'),
      ('build text','s: text.take(n))\n','s: answer)\n','answer_3'),
      ('subject field','subject\\x22:','source\\x22:','answer_2'),
      ('typed record','build\\x22:','built\\x22:','answer_33'),
    ]
    return refuse(run,body,tests,['why'],[(k,a,b,'why_'+case) for k,a,b,case in seeds],8,'release')
