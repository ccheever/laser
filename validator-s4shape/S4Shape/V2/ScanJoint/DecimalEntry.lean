import S4Shape.V2.ScanJoint.NondashRouting
import S4Shape.V2.ScanJoint.PunctEntryCode
import S4Shape.V2.Scan.DecimalLockstep

-- @ref LLP 0002.003#118-s4-the-route — reuse the identifier route's common prefix, then enter the actual decimal arms without a callee premise.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint)
open Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem digit_true_certificate (variant : Bool) (byte : BitVec 8)
    (digit : digitByte byte.toNat = true) :
    ∃ out, Symbolic.exec (locals variant) routeKeep noLengths [("c@1484",.bits .w8 byte)]
      (digitPrep variant) = .ok (out,none) ∧
      Symbolic.eval out noLengths (digitTest variant) = .ok (.bool true) := by
  have bounds : 48 ≤ byte.toNat ∧ byte.toNat ≤ 57 := by simpa [digitByte] using digit
  cases variant
  · have frozen : ∃ out, Symbolic.exec LaserFragment.fn_934.locals Scan.scanKeep noLengths
        [("c@1484",.bits .w8 byte)] ScanSplit.IdentPunct.digitPrep = .ok (out,none) ∧
        Symbolic.eval out noLengths (.local "$shortCircuitResult78") = .ok (.bool true) := by
      simp [ScanSplit.IdentPunct.digitPrep_shape,Symbolic.exec,Symbolic.eval,Symbolic.read_cons,
        Scan.scanKeep,Scan.scanReadonly,u8,Ty.accepts,Value.asBool,unsigned_ge,unsigned_le,
        Width.bits,BitVec.toNat_ofNat,bounds.1,bounds.2,BEq.beq,instBEqWidth.beq,
        Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    obtain ⟨out,run,reads⟩ := frozen
    refine ⟨out,?_,?_⟩
    · exact (ScanSplit.IdentPunct.exec_protect ["c@1484","begin@1610"] Scan.scanKeep
        LaserFragment.fn_934.locals noLengths ScanSplit.IdentPunct.digitPrep
        (by simp [ScanSplit.IdentPunct.Avoids,ScanSplit.IdentPunct.digitPrep_shape]) _).trans run
    · exact reads
  · refine ⟨[("c@1484",.bits .w8 byte)],rfl,?_⟩
    simp [digitTest,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
      byte_ge_eval,byte_le_eval,u8,Width.bits,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure,
      show (48#8).toNat = 48 from rfl,show (57#8).toNat = 57 from rfl,bounds.1,bounds.2]

structure EntryPoint (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) where
  frozen : Config
  variant : Config
  sync : Sync o frozen variant b.current b.cursor
  frozenReads : Inputs frozen (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  variantReads : Inputs variant (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  frozenTodo : frozen.todo = commitRest false o b
  variantTodo : variant.todo = commitRest true o b
  path : PairedPath o r.frozen r.variant
    {frozen with todo := .stmt ScanDecimal.arm :: frozen.todo}
    {variant with todo := .stmt ScanProgress.Decimal.arm :: variant.todo}

theorem decimal_entry (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (selected : ScanProgress.Decimal (byteAt o.af b.frozen.state.mem b.cursor)
      (byteAt o.af b.frozen.state.mem (b.cursor+1))) : Nonempty (EntryPoint o b r) := by
  let byte := b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)
  have digit : digitByte byte.toNat = true := selected.2.2
  have bounds : 48 ≤ byte.toNat ∧ byte.toNat ≤ 57 := by simpa [digitByte] using digit
  have slash : byte ≠ 47 := by intro same; simp [same] at bounds
  have dash : byte ≠ 45 := by intro same; simp [same] at bounds
  obtain ⟨entry⟩ := nonslash_entry o b r selected.1 slash
  obtain ⟨p,value⟩ := nondash_routing o b r entry dash
  have flag : ScanSplit.IdentPunct.identifierFlag byte p.vendor b.cursor = false := by
    rw [value]
    simp [ScanSplit.IdentPunct.identifierFlag,letterByte]
    omega
  have inputF : Inputs p.frozen [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact p.frozenReads _ (by simp [carry,byte])
  have inputV : Inputs p.variant [("c@1484",.bits .w8 byte)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact p.variantReads _ (by simp [carry,byte])
  obtain ⟨outF,execF,testF⟩ := digit_true_certificate false byte digit
  obtain ⟨outV,execV,testV⟩ := digit_true_certificate true byte digit
  obtain ⟨f,v,path,sync,_,_,todoF,todoV,keepF,keepV⟩ := select_pair p.sync
    (fun _ h => List.mem_append_left _ h) (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    (by have h := p.frozenTodo; change p.frozen.todo = .stmt (if ScanSplit.IdentPunct.identifierFlag byte p.vendor b.cursor then _ else _) :: _ at h
        simp only [flag,Bool.false_eq_true,ite_false] at h; rw [digit_shape] at h; exact h)
    (by have h := p.variantTodo; change p.variant.todo = .stmt (if ScanSplit.IdentPunct.identifierFlag byte p.vendor b.cursor then _ else _) :: _ at h
        simp only [flag,Bool.false_eq_true,ite_false] at h; rw [digit_shape] at h; exact h)
    execF execV testF testV
  let baseF := {f with todo := commitRest false o b}
  let baseV := {v with todo := commitRest true o b}
  have pendingF : f = {baseF with todo := .stmt ScanDecimal.arm :: baseF.todo} := by
    exact (Split.restore_todo todoF).symm
  have pendingV : v = {baseV with todo := .stmt ScanProgress.Decimal.arm :: baseV.todo} := by
    exact (Split.restore_todo todoV).symm
  exact ⟨⟨baseF,baseV,sync.with_todo _ _,carry_preserved p.frozenReads keepF,
    carry_preserved p.variantReads keepV,rfl,rfl,by rw [←pendingF,←pendingV]; exact p.path.trans path⟩⟩

#print axioms decimal_entry
end S4Shape.V2.ScanJoint.Decimal
