from pathlib import Path

def patch(src):
    text=src.replace('raise($code, vec!', 'deliver(stringify!($name), vec!')
    text=text.replace('panic!($message);','sentence(stringify!($name),vec![$($arg.into()),*]);')
    a=text.index('    #[cfg(exact_2d_seed_refusal)]')
    b=text.index('    exact_game_core::data::refusal::raise_refusal',a)
    text=text[:a]+'''    let mut arguments=arguments;
    let n=crate::g2::g2_delivery_count(arguments.len().try_into().unwrap(),cfg!(exact_2d_seed_refusal)).unwrap();
    arguments.truncate(n as usize);
''' +text[b:]
    return text+Path(__file__).with_suffix('.rs').read_text()
