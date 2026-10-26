import S4Shape.Local
import S4Shape.IdentLoads
import Validator.Showcase.LexerLeaf.Simple.At

-- @ref LLP 0002.003#118-s4-the-route — unchanged at semantics proved for V's own region/initialization contract.
namespace S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem read_summary_for (p : Program) (a : EntryInput) (fn : Function) (before : Config)
    (context : Assertion) (env : Symbolic.Env) (vs : List Value)
    (lengths : Name → EvalM Value) (fetch : Fetch)
    (lookup : p.function fn.name = .ok fn)
    (lens : context before → ∀ n, Sound (lengths n) (Validator.Showcase.FragmentV1.eval before.frame before.state (.len n)))
    (reads : context before → FetchSound p a before.frame before.state.mem before.state.initialized fetch)
    (executed : context before → ∃ env', execWith (readAtom fn.locals (fn.params.flatMap paramNames) lengths fetch)
      fn.locals (fn.params.flatMap paramNames) lengths env fn.body = .ok (env',some vs)) :
    FunctionSummary p a fn.name
      (fun t => Entry fn before t ∧ context t ∧ Inputs t env)
      (returns fun out t => out = vs ∧ Effect fn before t (fun _ => False)) := by
  intro fn' hfn
  rw [lookup] at hfn
  cases hfn
  apply Checked.triple
  intro c hc
  rcases hc with ⟨_,⟨rfl,ready⟩,hctx,inputs⟩
  obtain ⟨env',hexec⟩ := executed hctx
  obtain ⟨t,hpath,hframe,heffect,ha⟩ := execRead_sound p a fn.body c
    ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs inputs) (lens hctx) (reads hctx) hexec
  exact ⟨.returned,vs,t,hpath,rfl,
    effect_of_read ready hframe (segment_callers hpath.segment) heffect⟩


def VSource (a : EntryInput) (c : Config) : Prop :=
  InputContract shapeProgram a c.state.mem ∧
  c.frame.buffer "b" = .ok ⟨"b","b",.source,a.source,a.n+64,"u8",false⟩ ∧
  ∀ i, i < a.n+64 → c.state.initialized (a.source + BitVec.ofNat 64 i) = true

theorem source_name : shapeProgram.entry.source = "b" := by snapshot_rfl
theorem shape_max_input : shapeProgram.entry.maxInput = 16777214 := by snapshot_rfl

theorem padding_bytes : shapeProgram.entry.paddingBytes = 64 := by snapshot_rfl

theorem v_source_length_bound (h : VSource a c) : a.n+64 < 2^64 := by
  have hn := h.1.1
  rw [shape_max_input] at hn
  omega

theorem v_source_lengths (h : VSource a c) (name : Name) :
    Sound (sourceLengths a name) (Validator.Showcase.FragmentV1.eval c.frame c.state (.len name)) := by
  intro v hv
  unfold sourceLengths at hv
  split at hv
  next eq =>
    subst name
    cases hv
    simp [Validator.Showcase.FragmentV1.eval,h.2.1,v_source_length_bound h,u64,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  next ne => contradiction

theorem v_source_fetch (h : VSource a c) :
    FetchSound shapeProgram a c.frame c.state.mem c.state.initialized
      (byteFetch "b" a.source (a.n+64) c.state.mem) := by
  let region : Region := ⟨"b",.source,a.source,a.n+64,1,false⟩
  have member : region ∈ entryRegions shapeProgram a := by
    apply List.mem_append_left
    simp only [entryRegions,source_name,padding_bytes]
    exact List.mem_cons_self
  have nowrap : region.NoWrap := (h.1.2.2.2.2.2.2.1 region member).1
  exact byteFetch_sound shapeProgram a c.frame c.state.mem c.state.initialized "b" region
    h.2.1 shape_byte_layout member nowrap h.2.2

def VAtContract (a : EntryInput) : Prop :=
  ∀ (before : Config) (i : BitVec 64),
    FunctionSummary shapeProgram a "at"
      (fun c => Entry LaserFragment.fn_944 before c ∧ VSource a c ∧
        Inputs c [("i@698",.bits .w64 i)])
      (returns fun vs t => vs = [u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)] ∧
        Effect LaserFragment.fn_944 before t (fun _ => False))

theorem variant_at (a : EntryInput) : VAtContract a := by
  intro before i
  apply read_summary_for shapeProgram a LaserFragment.fn_944 before (VSource a)
    [("i@698", .bits .w64 i)]
    [u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)]
    (sourceLengths a) (byteFetch "b" a.source (a.n+64) before.state.mem)
  · unfold Program.function
    rw [functions_exact]
    rfl
  · exact v_source_lengths
  · exact v_source_fetch
  · intro source
    have hlen := v_source_length_bound source
    by_cases hi : i.toNat < a.n+64
    · have hi' : (i.toNat : Int) < (a.n : Int)+64 := by omega
      simp [hi,hi',LaserFragment.fn_944,BitVec.toNat_eq,execWith,readAtom,Symbolic.eval,
        Symbolic.evalList,Symbolic.read,paramNames,evalBinary,Value.asBool,Value.asNat,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BinOp.ctorIdx,
        Signedness.ctorIdx,Width.ctorIdx,Width.bits,BEq.beq,Ty.accepts,u8,u64,byteAt,byteFetch,sourceLengths,
        integer,instBEqWidth.beq,instBEqBinOp.beq,instBEqSignedness.beq,
        Nat.mod_eq_of_lt hlen,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    · have hi' : ¬ (i.toNat : Int) < (a.n : Int)+64 := by omega
      simp [hi,hi',LaserFragment.fn_944,BitVec.toNat_eq,execWith,readAtom,Symbolic.eval,
        Symbolic.evalList,Symbolic.read,paramNames,evalBinary,Value.asBool,Value.asNat,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BinOp.ctorIdx,
        Signedness.ctorIdx,Width.ctorIdx,Width.bits,BEq.beq,Ty.accepts,u8,u64,byteAt,byteFetch,sourceLengths,
        integer,instBEqWidth.beq,instBEqBinOp.beq,instBEqSignedness.beq,
        Nat.mod_eq_of_lt hlen,BitVec.ofNat_toNat,BitVec.setWidth_eq]


#print axioms variant_at
end S4Shape.IdentProof
