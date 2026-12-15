from join import src,joined
def deps():
    names=['num/'+x for x in 'records decimal lib writer utf8 digits text js'.split()]
    names+=['kernel/style/vendor/kernel/schema/'+x for x in 'types rom common build/rows numbers vocabulary node metrics'.split()]
    return '\n'.join(joined(src/'vendor'/(n+'.lsrk')).expandtabs(2) for n in names)
