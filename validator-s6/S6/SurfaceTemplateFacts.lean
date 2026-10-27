import S6.SurfaceContext
import S6.TemplateFullIR

-- @ref LLP 0002.003.001#8-the-s6-pilot — named source locals and shared reads at arbitrary template loop headers.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Validator.Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

def templateProgram : Surface.Program := frame :: predicates

def templateSourceValues (start limit scratch frames cursor : Nat) : List (String × Val) :=
  [("start",Val.nat .size start),("limit",Val.nat .size limit),("scratch",Val.nat .size scratch),
    ("frames",Val.nat .size frames),("i",Val.nat .size cursor)]

structure TemplateSourceHeader (a : EntryInput) (ir : Config) (ctx : Surface.Context)
    (start limit scratch frames cursor : Nat) : Prop where
  inputs : SourceInputs ctx (templateSourceValues start limit scratch frames cursor)
  source : ctx.buffer "b" = .ok (sourceBuffer a)
  tokens : ctx.buffer "toks" = .ok (tokenBuffer a)
  unreserved : ctx.reservations = []
  memory : ctx.heap.mem = ir.state.mem
  initialized : ctx.heap.initialized = ir.state.initialized

variable {a : EntryInput} {ir : Config} {ctx : Surface.Context}
variable {start limit scratch frames cursor : Nat}

theorem template_read_start (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    ctx.read "start" = .ok (Val.nat .size start) := h.inputs ("start",Val.nat .size start) (by simp [templateSourceValues])
theorem template_read_limit (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    ctx.read "limit" = .ok (Val.nat .size limit) := h.inputs ("limit",Val.nat .size limit) (by simp [templateSourceValues])
theorem template_read_scratch (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    ctx.read "scratch" = .ok (Val.nat .size scratch) := h.inputs ("scratch",Val.nat .size scratch) (by simp [templateSourceValues])
theorem template_read_frames (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    ctx.read "frames" = .ok (Val.nat .size frames) := h.inputs ("frames",Val.nat .size frames) (by simp [templateSourceValues])
theorem template_read_cursor (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) :
    ctx.read "i" = .ok (Val.nat .size cursor) := h.inputs ("i",Val.nat .size cursor) (by simp [templateSourceValues])

theorem template_source_byte (source : Source a ir)
    (h : TemplateSourceHeader a ir ctx start limit scratch frames cursor) (bound : cursor < a.n+64) :
    Surface.eval layouts p (fuel+2) ctx (.index "b" (.var "i")) =
      .ok (Val.nat .u8 (byteAt a ir.state.mem cursor)) := by
  have hn : a.n ≤ 16777214 := source.1.1.1
  have nval : (Val.nat .size cursor).asNat = .ok cursor := by
    simp [Val.nat,Val.asNat,Value.asNat,IntTy.width,Width.bits,Nat.mod_eq_of_lt (show cursor < 2^64 by omega)]
    rfl
  have read := element_read a ctx cursor h.source bound (source_nowrap source)
    (by rw [h.initialized]; exact source_initialized source cursor bound)
  simp only [Surface.eval,template_read_cursor h,nval,Surface.lift,Except.mapError,
    Bind.bind,Except.bind,Pure.pure,Except.pure,read]
  simp only [Val.nat,IntTy.width,byteAt,h.memory,Width.bits,BitVec.ofNat_toNat,BitVec.setWidth_eq]


theorem at_call_eval_for {p : Surface.Program} (a : EntryInput) (ctx : Surface.Context) (barg iarg : Surface.Expr)
    (n fuel : Nat) (hn : n < 2^64) (ha : a.n ≤ 16777214)
    (bval : Surface.eval layouts p (fuel+8) ctx barg = .ok (.buffer (sourceBuffer a)))
    (ival : Surface.eval layouts p (fuel+8) ctx iarg = .ok (Val.nat .size n))
    (nowrap : a.source.toNat + (a.n+64) ≤ 2^64)
    (initialized : ∀ i, i < a.n+64 → ctx.heap.initialized (a.source+BitVec.ofNat 64 i) = true)
    (unreserved : ctx.reservations = [])
    (lookup : p.find? (·.name == "at") = some atFn) :
    Surface.eval layouts p (fuel+9) ctx (.call "at" [barg,iarg]) =
      .ok (Val.nat .u8 (if n < a.n+64 then byteAt a ctx.heap.mem n else 0)) := by
  let callee : Surface.Context := {ctx with locals := [("b",.buffer (sourceBuffer a)),("i",Val.nat .size n)]}
  have buf : callee.buffer "b" = .ok (sourceBuffer a) := by
    simp [callee,Surface.Context.buffer,Surface.Context.read,unreserved,List.find?,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  have read (h : n < a.n+64) := element_read a callee n buf h nowrap (initialized n h)
  have call := pure_call_branch (layouts := layouts) (p := p) (fuel := fuel+8)
    (c := ctx) (name := "at") (fn := atFn) (args := [barg,iarg])
    (vs := [.buffer (sourceBuffer a),Val.nat .size n])
    lookup (by simp [bval,ival,Bind.bind,Except.bind,Pure.pure,Except.pure]) rfl rfl rfl
  rw [show fuel+9 = (fuel+8)+1 by omega,call]
  have test : Surface.eval layouts p (fuel+8) callee
      (.binary .lt (.var "i") (.len "b")) = .ok (.bool (n < a.n+64)) := by
    simp [Surface.eval,callee,Surface.Context.read,Surface.Context.buffer,checkedBinary,IntTy.signed,
      Val.nat,Value.asNat,Surface.lift,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Except.mapError,IntTy.width,IntTy.max,Width.bits,Option.toExcept,List.find?,
      sourceBuffer,unreserved,show (IntTy.size != .size) = false from rfl,Nat.mod_eq_of_lt hn,
      show a.n+64 ≤ 9007199254740991 by omega,
      Nat.mod_eq_of_lt (show a.n+64 < 2^64 by omega)]
  have index : Surface.eval layouts p (fuel+8) callee (.var "i") = .ok (Val.nat .size n) := rfl
  have load (h : n < a.n+64) : Surface.eval layouts p (fuel+8) callee
      (.index "b" (.var "i")) = .ok (Val.nat .u8 (byteAt a ctx.heap.mem n)) := by
    have fetch := read h
    have nat : (Val.nat .size n).asNat = .ok n := by
      simp [Val.nat,Val.asNat,Value.asNat,IntTy.width,Width.bits,Nat.mod_eq_of_lt hn]; rfl
    have vi : Surface.eval layouts p (fuel+7) callee (.var "i") = .ok (Val.nat .size n) := rfl
    rw [Surface.eval,vi]
    simp only [nat,Surface.lift,Except.mapError,Bind.bind,Except.bind,
      Pure.pure,Except.pure,fetch]
    simp only [Val.nat,IntTy.width,byteAt,Width.bits,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rfl
  change (do
    let v ← Surface.eval layouts p (fuel+8) callee (.binary .lt (.var "i") (.len "b"))
    if ← Surface.lift v.asBool then Surface.eval layouts p (fuel+8) callee (.index "b" (.var "i"))
    else Surface.eval layouts p (fuel+8) callee (.num .u8 0)) = _
  rw [test]
  by_cases h : n < a.n+64
  · simp [h,load h,Val.asBool,Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · simp [h,Surface.eval,Val.asBool,Surface.lift,Except.mapError,Bind.bind,Except.bind,Pure.pure,Except.pure,IntTy.max]

end S6.Pilot
