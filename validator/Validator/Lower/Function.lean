import Validator.Lower.Scanning
import Validator.Lower.Source

/-!
[inferred] Function composition over the original 84 words. Source fuel is
shared by the sequential loops; the machine count charges both independently.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — entry-to-return composition.
-/
namespace Validator.Lower
open Showcase.IdentStep
set_option maxRecDepth 8192
set_option maxHeartbeats 100000
set_option backward.isDefEq.respectTransparency true

@[simp] theorem exec_seq_fun (f : Nat) (a b : Showcase.Stmt) :
    Showcase.exec f (.seq a b) = fun s => (Showcase.exec f a s).bind (Showcase.exec f b) := by
  funext s
  exact Showcase.exec_seq f s a b
@[simp] theorem exec_skip_fun (f : Nat) : Showcase.exec f .skip = some := by funext s; exact Showcase.exec_skip f s

theorem while_x2 (c : Showcase.Cond) (b : Showcase.Stmt) (hb : loopFree b = true)
    (keep : ∀ s, (eval b s).x 2 = s.x 2) (f : Nat) (s t : Showcase.State)
    (he : Showcase.exec f (.while c b) s = some t) : t.x 2 = s.x 2 := by
  induction f generalizing s with
  | zero =>
    cases hc : c.eval s <;> simp [Showcase.exec,hc] at he
    rw [← he]
  | succ f ih =>
    cases hc : c.eval s with
    | false => have ht : s = t := by simpa [Showcase.exec,hc] using he
               rw [← ht]
    | true =>
      rw [Showcase.exec,hc,eval_correct b hb] at he
      exact (ih (eval b s) he).trans (keep s)

theorem scanning_x2 (b : Showcase.Stmt) (hb : loopFree b = true)
    (keep : ∀ s, (eval b s).x 2 = s.x 2) (f : Nat) (s t : Showcase.State)
    (he : Showcase.exec f (scanning b) s = some t) : t.x 2 = s.x 2 := by
  apply while_x2 (eq 5 16) b hb keep f (s.setX 5 16) t
  simpa [scanning,i,imm,Showcase.Instr.eval,Showcase.Arg.eval] using he

theorem body_x2 (s : Showcase.State) :
    (eval spaceBody s).x 2 = s.x 2 ∧ (eval identBody s).x 2 = s.x 2 := by
  constructor <;> rfl

theorem function_path (a : Showcase.Spec.Args) (base : Addr) (f : Nat)
    (s : Arm64.State) (t : Showcase.State) (hpc : s.pc = base)
    (h2 : (view s).x 2 = a.out) (hn : a.out.toNat+16 < 2^64)
    (hdata : Showcase.Spec.Contract s.mem a) (hsrc : (view s).x 0 = a.src)
    (hpos : ((view s).x 1).toNat ≤ a.n)
    (he : Showcase.exec f program (view s) = some t) :
    ∃ xs, view (execList xs s) = t ∧ (execList xs s).pc = base+332 ∧
      xs.length ≤ 46*f+41 ∧ FramedPath base (outputRegion a) xs s ∧ SafePath a xs s := by
  let cs := trace constants s
  generalize hsc : execList cs s = sc
  have hc : Showcase.exec f constants (view s) = some (view sc) := by
    have hh := trace_correct constants (by decide) f s
    change Showcase.exec f constants (view s) = some (view (execList cs s)) at hh
    simpa only [hsc] using hh
  have cpc : sc.pc = base+32 := by rw [← hsc,trace_pc constants (by decide),hpc]; rfl
  have cf := constants_framed base (outputRegion a) s (by simpa using hpc)
  have cx : (view sc).x 2 = a.out := by
    rw [← hsc,trace_semantics constants (by decide)]
    exact h2
  have cinv : ScanInv s.mem a (view sc) := by
    obtain ⟨v,hcv,hx,hm,hr⟩ := constants_correct f (view s)
    have hh : view sc = v := Option.some.inj (hc.symm.trans hcv)
    rw [hh]
    exact ⟨hm,by rw [hx]; exact hsrc,by rw [hx]; exact hpos,hr⟩
  have csafe : SafePath a cs s := trace_safe a constants (by decide) s (by
    simp [constants,Showcase.block,i,Footprints,Footprint])
  simp only [program,Showcase.block,List.foldr,Showcase.exec_seq,Showcase.exec_skip,
    Option.bind_fun_some] at he
  rw [hc] at he
  cases hw : Showcase.exec f (scanning spaceBody) (view sc) with
  | none => simp [hw] at he
  | some u =>
    obtain ⟨ws,wview,wpc,wlen,wframe,wsafe,winv⟩ := space_scanning_safe s.mem a hdata base (outputRegion a) f sc u cinv cpc hw
    generalize hsw : execList ws sc = sw at wview wpc winv
    have wx : (view sw).x 2 = a.out := by
      rw [wview]
      exact (scanning_x2 spaceBody (by decide) (fun v => (body_x2 v).1) f _ _ hw).trans cx
    let ss := trace starts sw
    generalize hst : execList ss sw = st
    have hs : Showcase.exec f starts u = some (view st) := by
      rw [← wview]
      have hh := trace_correct starts (by decide) f sw
      change Showcase.exec f starts (view sw) = some (view (execList ss sw)) at hh
      simpa only [hst] using hh
    have spc : st.pc = base+148 := by
      rw [← hst,trace_pc starts (by decide),wpc]
      simp [show (code starts).length = 13 by decide,BitVec.add_assoc]
    have sf := starts_framed base (outputRegion a) sw wpc
    have sx : (view st).x 2 = a.out := by
      rw [← hst,trace_semantics starts (by decide)]
      simp only [starts,Showcase.block,List.foldr,eval]
      split
      · exact wx
      · split <;> exact wx
    have ssafe : SafePath a ss sw := trace_safe a starts (by decide) sw
      (starts_footprints a (view sw) hdata.srcNoWrap winv.src winv.pos)
    have sinv : ScanInv s.mem a (view st) := by
      obtain ⟨v,hsv,h1,_,hm,h0,_,_,_,hr⟩ := starts_correct f (view sw) winv.ready
      have hh : view st = v := by
        have hh := trace_correct starts (by decide) f sw
        change Showcase.exec f starts (view sw) = some (view (execList ss sw)) at hh
        rw [hst] at hh
        exact Option.some.inj (hh.symm.trans hsv)
      rw [hh]
      exact ⟨hm.trans winv.mem,h0.trans winv.src,by rw [h1]; exact winv.pos,hr⟩
    have hrest : Showcase.exec f (.ite ⟨.ne,9,imm 0⟩
        (Showcase.block [i (.mov 7 (.reg 1)),scanning identBody,emit]) .skip) (view st) = some t := by
      simpa only [Showcase.block,List.foldr,exec_seq_fun,exec_skip_fun,Option.bind_fun_some,Option.bind_some,hw,hs] using he
    let c : Showcase.Cond := ⟨.ne,9,imm 0⟩
    let hd : List Arm64.Instr := [cmp c,.branchCond (condCode c.op ^^^ 1#4) 180]
    generalize hsh : execList hd st = sh
    have hf : FramedPath base (outputRegion a) hd st := head_framed base _ 37 c 180 st (by decide) spc
    have hv : view sh = view st := by rw [← hsh]; exact head_view _ _ _
    have hlc : cs.length = 8 := rfl
    have hls : ss.length ≤ 13 := trace_length starts (by decide) sw
    let front := cs++ws++ss++hd
    have hpref : execList front s = sh := by simp only [front,execList_append,hsc,hsw,hst,hsh]
    have hpf : FramedPath base (outputRegion a) front s := by
      simp only [front,framed_append,execList_append,hsc,hsw,hst]
      exact ⟨⟨⟨cf,wframe⟩,sf⟩,hf⟩
    have hpsafe : SafePath a front s := by
      simp only [front,safe_append,execList_append,hsc,hsw,hst]
      exact ⟨⟨⟨csafe,wsafe⟩,ssafe⟩,safe_head _ _ _ _⟩
    cases hcond : c.eval (view st) with
    | false =>
      have ht : view st = t := by simpa [Showcase.exec_ite,c,hcond] using hrest
      refine ⟨front, by rw [hpref,hv,ht], ?_, ?_,hpf,hpsafe⟩
      · rw [hpref]
        rw [← hsh]
        change (execList [cmp c,.branchCond (condCode c.op ^^^ 1#4) 180] st).pc = _
        rw [head_pc,hcond]
        simp [spc,BitVec.add_assoc]
      · simp only [front,List.length_append,hd,List.length_cons,List.length_nil]
        omega
    | true =>
      have hhp : sh.pc = base+156 := by
        rw [← hsh]
        change (execList [cmp c,.branchCond (condCode c.op ^^^ 1#4) 180] st).pc = _
        rw [head_pc,hcond]
        simp [spc,BitVec.add_assoc]
      let mv := lower (.mov 7 (.reg 1))
      generalize hsm : execList mv sh = sm
      have hm : view sm = Showcase.Instr.eval (view st) (.mov 7 (.reg 1)) := by
        rw [← hsm,mov_correct, hv]
      have mpc : sm.pc = base+160 := by
        rw [← hsm,lower_pc (.mov 7 (.reg 1)),hhp]
        simp [lower,BitVec.add_assoc]
      have mf : FramedPath base (outputRegion a) mv sh := segment_framed base _ 39 mv (by decide) (by decide) sh hhp
      have htrue : (Showcase.exec f (scanning identBody) (view sm)).bind (Showcase.exec f emit) = some t := by
        simpa [Showcase.exec_ite,c,hcond,Showcase.block,i,hm,exec_seq_fun,exec_skip_fun] using hrest
      have minv : ScanInv s.mem a (view sm) := by
        rw [hm]
        exact ⟨sinv.mem,by simpa [Showcase.Instr.eval,Showcase.State.setX] using sinv.src,
          by simpa [Showcase.Instr.eval,Showcase.State.setX] using sinv.pos,
          by simpa [Showcase.Instr.eval,Showcase.State.setX,Ready] using sinv.ready⟩
      have msafe : SafePath a mv sh := lower_safe a _ _ trivial
      cases hi : Showcase.exec f (scanning identBody) (view sm) with
      | none => simp [hi] at htrue
      | some v =>
        obtain ⟨ids,iview,ipc,ilen,iframe,isafe,iinv⟩ := ident_scanning_safe s.mem a hdata base (outputRegion a) f sm v minv mpc hi
        generalize hsi : execList ids sm = si at iview ipc iinv
        have ix : (view si).x 2 = a.out := by
          rw [iview]
          have hi2 := scanning_x2 identBody (by decide) (fun q => (body_x2 q).2) f _ _ hi
          rw [hi2,hm]
          simpa [Showcase.Instr.eval,Showcase.State.setX] using sx
        let es := trace emit si
        have hemit : view (execList es si) = t := by
          have hh : Showcase.exec f emit (view si) = some t := by
            simpa only [hi,Option.bind_some,iview] using htrue
          rw [trace_correct emit (by decide) f si] at hh
          exact Option.some.inj hh
        have ef := emit_framed a base si ipc ix hn
        have esafe : SafePath a es si := trace_safe a emit (by decide) si (emit_footprints a (view si) hn ix)
        refine ⟨front++mv++ids++es, ?_, ?_, ?_, ?_, ?_⟩
        · simpa only [execList_append,hpref,hsm,hsi] using hemit
        · simp only [execList_append,hpref,hsm,hsi]
          rw [trace_pc emit (by decide),ipc]
          simp [show (code emit).length = 11 by decide,BitVec.add_assoc]
        · have hle : es.length = 11 := rfl
          have hlm : mv.length = 1 := rfl
          simp only [List.length_append,front,hd,List.length_cons,List.length_nil]
          omega
        · simp only [framed_append,execList_append,hpref,hsm,hsi]
          exact ⟨⟨⟨hpf,mf⟩,iframe⟩,ef⟩
        · simp only [safe_append,execList_append,hpref,hsm,hsi]
          exact ⟨⟨⟨hpsafe,msafe⟩,isafe⟩,esafe⟩

#print axioms while_x2
#print axioms scanning_x2
#print axioms body_x2
#print axioms function_path
end Validator.Lower
