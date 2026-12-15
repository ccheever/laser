import os,re
from pathlib import Path as P
from harvest import cargo,native,pkg
from adapter.install import install
engine='exact-core-engine'

def full(rust,tree,stage):
    cargo(tree,'dialog_order',[engine,'--lib','dialog_commands_follow_action_order'],stage,native,True)
    cargo(tree,'worker',['exact-engine-worker'],stage,allow=True)
    cargo(tree,'engine',[engine],stage,allow=True)
    if stage['engine']['exit']:
        args=[engine,'--lib']
        for target in sorted((rust/pkg/'tests').glob('*.rs')):
            if target.stem!='contract': args+=['--test',target.stem]
        cargo(tree,'remaining',args,stage,allow=True)
        cargo(rust,'stock_contract',[engine,'--test','contract'],stage,allow=True)

if __name__=='__main__':
    from check import tree,rust,abi
    os.environ['CE_ROUTES_ABI']=str(abi)
    full(rust,tree,{})
