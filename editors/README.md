# Laser S highlighting

Both editors recognize `.lsrs` and the `.lsrr` files used by the Laser S
examples. They use your color scheme and work without a compiler. Both
keep literal tabs for indentation and display each tab as three columns.
Run the commands below from the repository root.

## Vim

Install the Vim package and restart Vim. The package also works with the
macOS system Vim when its default file detection and colors are off.

```sh
mkdir -p ~/.vim/pack/laser/start
cp -R editors/vim ~/.vim/pack/laser/start/laser-s
```

To try it for one session without installing, run this from the repository root.

```sh
vim --cmd 'set runtimepath^=./editors/vim' path/to/file.lsrr
```

## VS Code

Try it in an Extension Development Host window.

```sh
code --extensionDevelopmentPath="$PWD/editors/vscode" path/to/file.lsrr
```

To install it locally, build a VSIX with Node.js 24 and open it with
**Extensions: Install from VSIX…** in the Command Palette.

```sh
mkdir -p target
(cd editors/vscode && npx --yes @vscode/vsce@4.1.1 package --no-dependencies \
  --allow-missing-repository --skip-license --out ../../target/laser-s.vsix)
```

## Quick check

Save this as `sample.lsrs`. The name after `law`, the type `u32`, the
range `..<` and the assertion should stand out. Only the last `//` starts
a comment.

```text
law indices(rows: u32[]):
	for i in 0..<rows.len:
		note "row // index", i // show the index
		assert i < rows.len
```
