if exists('b:did_ftplugin')
  finish
endif
let b:did_ftplugin = 1

" Laser S requires a literal tab for each indentation level.
setlocal tabstop=3 shiftwidth=3 noexpandtab softtabstop=0
let b:undo_ftplugin = 'setlocal tabstop< shiftwidth< expandtab< softtabstop<'
