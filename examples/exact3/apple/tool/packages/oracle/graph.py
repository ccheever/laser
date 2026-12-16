"""Join the lead's original providers, including its private plan-reader projection."""
from pathlib import Path
import os,re,sys
root=Path(os.environ.get('AT_PACKAGE_ROOT','..')).resolve()
sys.path.insert(0,str(root/'oracle'))
from projections import selected
sys.path.pop(0)

# Same private dependency set as the lead's pkgplan suite.
plan={
    'types':'PLAN_NONE PlanStrId PlanBytes PlanText PlanTable PlanModulesRow PlanViewsRow',
    'schema/wire':'plan_schema_wire_size plan_rows_new plan_rows_lent plan_schema_little plan_schema_wire_row',
    'schema/rows':'plan_rows_fits plan_rows_get',
    'pool':'plan_text_byte',
    'generated/typed':'PLAN_LAYOUT_MODULES plan_modules_read PLAN_LAYOUT_VIEWS plan_views_read',
}
def projection(path,text,otherwise):
    if path.is_relative_to(root/'vendor/plan'):
        key=path.relative_to(root/'vendor/plan').with_suffix('').as_posix()
        if key in plan:return selected(text,plan[key])
    return otherwise(path,text)

def standalone():
    parts=[selected((root/'types.lsrk').read_text(),'AtSpan AtPackages AtPackageBuild AtGraph AtOperation')]
    for name in Path('order').read_text().splitlines():
        path=root/name[3:] if name.startswith('../') else Path(name)
        text=projection(path.resolve(),path.read_text(),lambda p,t:t)
        parts.append(re.sub('(?m)^pub fn ', 'fn ', text) if name.startswith('../') else text)
    return re.sub(r'^from .*$','', '\n'.join(parts),flags=re.M)
