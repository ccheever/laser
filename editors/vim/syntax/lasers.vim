" Laser S
if exists('b:current_syntax')
  finish
endif

syntax case match
syntax match laserSCall /\<[a-z_]\w*\ze\s*(/

" Declaration words such as sum are also common local names.
syntax match laserSDeclaration /^\%(fast\|raw\)\>/ nextgroup=laserSFunctionName skipwhite
syntax match laserSDeclaration /^\%(raw\s\+\)\?\%(record\|sum\|type\)\>/ nextgroup=laserSTypeName skipwhite
syntax match laserSDeclaration /^const\>/ nextgroup=laserSConstantName skipwhite
syntax match laserSDeclaration /^use\>/ nextgroup=laserSModule skipwhite
syntax match laserSDeclaration /\<\%(fn\|law\)\>/ nextgroup=laserSFunctionName skipwhite
syntax match laserSFunctionName /\h\w*/ contained
syntax match laserSTypeName /\h\w*/ contained
syntax match laserSConstantName /\h\w*/ contained
syntax match laserSModule /\h\w*/ contained

syntax keyword laserSStorage pub extern inline let var
syntax match laserSStorage /\<\%(read\|edit\|shared\)\>\ze\s\+\h/
syntax keyword laserSControl if else match while for in return try break continue pass wait
syntax match laserSControl /\<at\s\+once\>\ze\s*:/
syntax match laserSControl /\<change\>\ze\s\+\h\w*\s*:/
syntax keyword laserSProof needs gives keep assert note
syntax match laserSProof /\<\%(each\|fails\)\>\ze\s\+\w/
syntax match laserSProof /\<ships\>\ze\%(\s\+\%(no\>\|only\>\|\d\)\|\s*$\)/
syntax keyword laserSOperator and or not as with
syntax match laserSOperator /\<by\>\ze\s\+\w/
syntax match laserSOperator /\.\.[<+]\|->\|<<%\?=\?\|>>=\?\|[+*-]%\?=\?\|[!<>=\/%&|^~]=\?/
syntax keyword laserSBoolean true false
syntax match laserSType /\v<([ui](8|16|32|64)|f(32|64))(x\d+)?>/
syntax keyword laserSType bool
syntax match laserSType /\<arm64\>\ze:/
syntax match laserSType /\<\u\w*\>/
syntax match laserSConstant /\<\u[A-Z0-9_]\+\>/
syntax match laserSNumber /\v<(0x[0-9a-fA-F_]+|0b[01_]+|\d[0-9_]*(\.\d[0-9_]*)?([eE][+-]?\d+)?)>/

syntax match laserSEscape /\\\%(x\x\x\|.\)/ contained
syntax region laserSString start=/"/ skip=/\\\\\|\\"/ end=/"/ oneline contains=laserSEscape
syntax region laserSCharacter start=/'/ skip=/\\\\\|\\'/ end=/'/ oneline contains=laserSEscape
syntax match laserSComment +//.*+

highlight default link laserSDeclaration Structure
highlight default link laserSFunctionName Function
highlight default link laserSTypeName Type
highlight default link laserSConstantName Constant
highlight default link laserSModule Include
highlight default link laserSStorage StorageClass
highlight default link laserSControl Statement
highlight default link laserSProof PreProc
highlight default link laserSOperator Operator
highlight default link laserSBoolean Boolean
highlight default link laserSType Type
highlight default link laserSConstant Constant
highlight default link laserSCall Function
highlight default link laserSNumber Number
highlight default link laserSEscape SpecialChar
highlight default link laserSString String
highlight default link laserSCharacter Character
highlight default link laserSComment Comment

let b:current_syntax = 'lasers'
