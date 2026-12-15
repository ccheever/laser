# Run the unmodified math port's K shader expansion on the pinned definitions.
math = here/"vendor/game/math"
tokens=(math/"oracle/adapter/tokens.rs").read_text()
sampling=(game/"core/src/sampling.rs").read_text()
sampling=sampling[sampling.index("exact_game_math::shader_fns!"):].replace("exact_game_math::shader_fns!", "shader_fns!")
(out/"tokens.rs").write_text(tokens+sampling)
run("rustc","--edition=2021",out/"tokens.rs","-o",out/"tokens",cwd=game)
(out/"sampling.def").write_text(run(out/"tokens").stdout)
expand="\n".join((here/file).read_text() for file in (here/"modules").read_text().split() if file.startswith("vendor/") and Path(file).name in ("types.lsrk","digest.lsrk","text.lsrk","codec.lsrk","shader_fns.lsrk","expand.lsrk"))
(out/"expand.lsrk").write_text(expand)
run(laser,"build","expand.lsrk","--lean","--release","--target=wasm32","-o","expand.wasm")
run("node",math/"shaders/build.mjs")
