from join import src,joined
def deps():
    names=['num/'+x for x in 'records decimal lib writer utf8 digits text js'.split()]
    names+=['kernel/style/vendor/kernel/schema/'+x for x in 'types rom common build/rows numbers vocabulary node metrics'.split()]
    names+=['kernel/style/words','forma/core/name']
    inputs=[src/'vendor'/(n+'.lsrk') for n in names]
    inputs.extend(src/f for f in ('params/text.lsrk','design/theme.lsrk','design/scan.lsrk'))
    return '\n'.join(joined(f).expandtabs(2) for f in inputs)
