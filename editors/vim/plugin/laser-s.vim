" The system vimrc skips defaults.vim. Enable only the Laser S handlers.
augroup LaserS
  autocmd!
  if !exists('g:did_load_filetypes')
    runtime ftdetect/lasers.vim
  endif
  if !exists('g:did_load_ftplugin')
    autocmd FileType lasers runtime ftplugin/lasers.vim
  endif
  if !exists('g:syntax_on')
    autocmd FileType lasers if !exists('g:syntax_on') | syntax manual | endif
    autocmd FileType lasers setlocal syntax=lasers
  endif
augroup END
