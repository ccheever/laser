def mutations():
    return [
        ('receipt length','value.len!=64','value.len!=63'),
        ('launch rotation','if op==0: previous=0','if false: previous=0'),
        ('page status','if reopened: steps[8]=0','if not reopened: steps[8]=0'),
        ('input transfer','steps[5]=input','steps[5]=0'),
        ('reuse','if op>=2: steps[4]=1','if op>2: steps[4]=1'),
    ]
