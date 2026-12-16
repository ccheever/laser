"""Run the catalogue loader on the original SDK read-count test."""
case="catalogue_hashes_each_input_once_with_four_or_thirty_two_recipes"
entries={"select":("load_recipes","catalogue_tests.rs",case)}


def install(source,adapters,probes):
    first=source.index("    fn load_recipes(")
    end=source.index("\n    }",first)+6
    stock=source[first:end].replace("fn load_recipes(","fn at_stock_load_recipes(",1)
    source=source[:first]+source[end:]
    first=source.index("fn directory(simulator:")
    end=source.index("\n}",first)+2
    directory=source[first:end].replace("fn directory(","fn at_stock_directory(",1)
    source=source[:first]+source[end:]
    code=(adapters/"select.rs").read_text()
    if probes:
        code+="\n"+directory+"\nimpl Catalogue {\n"+stock.replace("directory(simulator, &key)","at_stock_directory(simulator, &key)")+"\n}\n"
        sig="        use crate::at_bridge as k;"
        assert code.count(sig)==1
        code=code.replace(sig,'''        if std::env::var_os("AT_RETURN_RUST_load_recipes").is_some() {
            return Self::at_stock_load_recipes(simulator, recipes, read);
        }
'''+sig)
        call="let next = k::at_catalogue_load_step(phase, selection, n as u32, &mut index).unwrap();"
        assert code.count(call)==1
        code=code.replace(call,'''let next = if std::env::var_os("AT_SKIP_select").is_some() { 7 }
                       else { k::at_catalogue_load_step(phase, selection, n as u32, &mut index).unwrap() };
            let next = if std::env::var_os("AT_REPLACE_select").is_some() { 7 } else { next };''')
    return source+"\n"+code+"\n"


def keys(source,probes):
    first=source.index("    pub(super) fn key(&self, package:")
    end=source.index("\n    }",first)+6
    stock=source[first:end].replace("fn key(","fn at_stock_key(",1)
    body=source[first:source.index("\n",first)+1]
    if probes:
        body+='''        if std::env::var_os("AT_RETURN_RUST_load_recipes").is_some() {
            return self.at_stock_key(package, target, args);
        }
'''
    body+='''        let (data, cuts) = super::at_compile_words(args);
        let p = self.packages.get(package).map(|v| &v.hash[..]).unwrap_or(&[]);
        let t = self.targets.get(target).map(|v| &v.0[..]).unwrap_or(&[]);
        let mut bytes = [0; 64];
        let n = crate::at_bridge::at_catalogue_key(self.bypass.is_some(), &self.common,
            p, t, &data, &cuts[1..], &mut bytes).expect("K archive key");
        assert_eq!(n, 64);
        std::str::from_utf8(&bytes).unwrap().to_owned()
    }'''
    return source[:first]+body+("\n"+stock if probes else "")+source[end:]
