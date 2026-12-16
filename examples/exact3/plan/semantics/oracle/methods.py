"""Independent inventory of the public entry points claimed by this overlay."""
import re

# Keep this independent of overlay.replace. A missing replacement must fail even
# when another method happens to use the same generated binding.
lib = {name:'ffi::plan_'+name+'(' for name in """
    is_portable_asset_path is_css_family_name is_account_source runner_owned_source
    host_owned_source hatch_platform_bit account_field owner_region route_hold_slot fetch_parts
""".split()}
lib.update({
    'fmt#0':'diagnostics::icon(', 'fmt#1':'diagnostics::display(',
    'at':'diagnostics::at(', 'raw_for_icon':'ffi::plan_semantics_icon(',
    'unscoped':'ffi::plan_semantics_source(0,', 'host_owned':'validation::source(self,1)',
    'account_scoped':'validation::source(self,2)',
    'validate_semantics':'validation::validate(self,None)',
    'validate_mutation_slot':'validation::validate(self,Some(',
    'redecode':'codec_k::redecode(', 'with_design':'codec_k::design(',
    'without_compiled_values':'edits::data(&mutcandidate,&[],true)',
    'clear_account_initials':'edits::data(self,sources,false)',
    'view_named':'edits::view(', 'module_named':'edits::named(self,2,',
    'fetch_named':'edits::named(self,3,', 'route_static_pages':'edits::pages(',
    'package_extensions':'edits::packages(',
})
for call,first,names in [
    ('validation::query',1,'list_maximum list_length_violation pagination persistable'),
    ('edits::edit',1,'add_hatch add_view set_module_substitute set_tool_face'),
    ('edits::lookup',5,'handles_hatch resource_each view_event_name route_guard_resources'),
]:
    for tag,name in enumerate(names.split(),first):
        lib[name]=f'{call}(self,{tag},'
components={name:f'self.component_call({tag},' for tag,name in enumerate("""
    validate_components is_component_region component_action_prop def_frame use_frame component_prop
""".split())}

def bodies(text):
    methods={}
    for m in re.finditer(r'(?m)^( *)(?:pub(?:\(crate\))? fn (\w+)|fn (fmt))\b[^{]*\{',text):
        name=m[2] or ('fmt#1' if 'fmt#0' in methods else 'fmt#0')
        end=text.index('\n'+m[1]+'}',m.end())
        methods[name]=''.join(text[m.end():end].split())
    return methods

def check(tree,rust):
    checked={}
    for module,required in [('lib',lib),('components',components)]:
        path='plan/src/'+module+'.rs'
        stock=bodies((rust/path).read_text())
        actual=bodies((tree/path).read_text())
        changed={name for name in stock if stock[name]!=actual.get(name)}
        assert changed==set(required),(module,'missing or unexpected replacements',changed^set(required))
        for name,call in required.items():
            assert call in actual[name] and call not in stock[name],(module,name,call)
        checked[module]=sorted(required)
    return checked
