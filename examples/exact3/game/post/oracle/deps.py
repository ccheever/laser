import sys,json,pathlib
libs={}
for line in sys.stdin:
    item=json.loads(line)
    if item['reason']=='compiler-artifact':
        for path in item['filenames']:
            if path.endswith(('.rlib','.dylib','.so')):
                libs[item['target']['name']]=pathlib.Path(path)
for directory in sorted({p.parent for p in libs.values()}):
    print('-Ldependency='+str(directory))
for name in ('exact_game_post','exact_game_derive','exact_gpu_device','exact_game_core','exact_game_render_core','libm','exact_game_2d','exact_game_mesh'):
    print('--extern',name+'='+str(libs[name]),sep='\n')
