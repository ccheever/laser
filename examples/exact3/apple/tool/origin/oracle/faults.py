"""One isolated behavioral change per public origin entry in addition to kmutate."""
from pathlib import Path
import hashlib, json, os, re, subprocess

changes={
    'transport':('and not account','and account'),
    'fragment':('field>6 and field<grant','field>=6 and field<grant'),
    'record':('var prev: u32=5','var prev: u32=4'),
    'facts':('facts|4096','facts|2048'),
    'unsupported':('mask=mask|1024','mask=mask|512'),
    'lacking':('b", "','b"; "'),
    'at_selected':('stage<5','stage<4'),
    'select_in':('manifest==3: return 4','manifest==3: return 5'),
    'account_message':('declares','requires'),
    'range':('status!=1','status==1'),
    'compile':('if session: return 2','if session: return 1'),
    'select':('if drawers: return 5','if drawers: return 0'),
    'at_admit_ios_collection':('qualify or account','qualify and account'),
    'publish':('kind>2','kind>3'),
    'view_prefix':('exact_account_view_','exact_origin_view_'),
    'message':('served collection','origin collection'),
    'entitle':('if not parent','if parent'),
    'entitlement':('Keychain.entitlements.der','Keychain.entitlements.xml'),
    'auth_link':('-framework','-library'),
    'link':('account and simulator','account and not simulator'),
    'start_arg':('_exact_account_origin_begin','_exact_apple_origin_start'),
    'build':('reference or development','reference and development'),
    'product_archive':('b"inputs"','b"input"'),
    'product_error':('release host','debug host'),
    'directory':('b"-projected"','b"-flat"'),
    'recipe_flags':('exact_vectors','exact_vector'),
    'suffix':('b"-img"','b"-images"'),
    'command':('startup-probe','startup_probe'),
    'at_build_target_origin_archive':('stage==6','stage==5'),
    'appkit':('import AppKit','import UIKit'),
    'startup':('Origin.h','Clock.h'),
    'assets':('origin.plan','product.plan'),
}

def verify(root,work,env,pin,collect=False):
    data=json.loads((root/'faults.json').read_text())
    receipts=json.loads((root/'mutations.json').read_text())
    assert data['pin']==pin and data['identity']==receipts['identity']
    assert data['identity']==hashlib.sha256(json.dumps(receipts['results'],sort_keys=True).encode()).hexdigest()
    assert len(data['refused'])==len(changes)
    return data
