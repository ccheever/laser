def replace_ordered(p,here):
    # Keep type declarations, const empty storage and standard trait glue
    # (Index, Default, PartialEq, Extend, FromIterator). The tests directly
    # move all opaque payloads to the first leaf to seed an unsplit tree.
    path=p/'ordered.rs'
    raw=path.read_text().replace('use std::cmp::Ordering;','')
    def part(a,b):
        start=raw.index(a)
        return raw[start:raw.index(b,start)]
    body=raw[:raw.index('// The web module')]+part('impl<K, V> Map<K, V>','    pub fn is_empty(')+part('    fn leaf(', '    fn leaves(')
    body+='}\n'+(here/'ordered.rs').read_text()+'impl<K,V> Map<K,V>{\n'
    body+=part('    pub fn get<Q:', '    fn remove_at(')
    body+=part('    pub fn remove<Q:', '    fn bound<Q:')
    body+=part('    pub fn get_or_try_insert','    fn insertion(')
    body+=part('    pub fn insert(&','fn pair<').replace('self.insertion(','self.search(')
    body+=part('struct Exact<','impl<K, V> IntoIterator')+raw[raw.index('impl<K: Ord, V> Extend'):]
    body=body.replace('self.len == other.len', 'self.len() == other.len()')
    path.write_text(body)
