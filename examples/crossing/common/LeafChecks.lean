-- @ref LLP 0049.017.014#executing-the-provider
import Mount
namespace LeafChecks
open Route ByteLeaf RunScan

-- Full state is observable here. Dirty high length bits are deliberate.
def args (n : Word) : Regs := fun
  | 0 => 67 | 1 => 0x1234567800000000 + n | 2 => 1664 | 30 => 400 | _ => 11

def buffer (first second : Word) : Journal.Memory := fun a =>
  if a == 64 then first <<< 24 else if a == 68 then second else 0x22222222

def change (p : Text) (i w : Nat) : Text :=
  {p with code := p.code.set i (p.code[i]!.1,w)}

def probe (p : Text) (k : LoopBody.Shape) (n : Nat) (first tail : Word) :=
  let r := args (ScanLaw.idx n)
  p.run (buffer first tail) 0 (allowance k n) {r := r} []

def logOf (result : Option ReturnState) := result.map ReturnState.log

theorem dirty : Grant (args 3) (ByteView.read (buffer 128 0xff22)) [128,34,255] := by
  constructor <;> first | exact ⟨rfl,rfl,rfl,trivial⟩ | decide +kernel

theorem one : Grant (args 1) (ByteView.read (buffer 65 0)) [65] := by
  constructor <;> first | exact ⟨rfl,trivial⟩ | decide +kernel

example : ByteLeaf.edits [.write 104 7,.read 80 0,.write 100 3,.write 104 1] =
    [⟨104,1,false⟩,⟨100,3,false⟩,⟨104,7,false⟩] := by rfl

-- An unsigned byte, signed byte, and byte of a larger load differ.
example : extended 0 0x3868680b = some (.loadByte 11 0 8) := by rfl
example : extended 0 0x3868480b = none := by rfl
example : extended 0 0x387f680b = none := by rfl
example : extended 0 0x3868681f = none := by rfl
example : extended 0 0x38e8680b = some (.byte 0 8) := by rfl
example : extended 0 0x13001d6b = some (.registers (.signedByte 11 11)) := by rfl
example : extended 0 0x93401d6b = none := by rfl
example : extended 0 0x2a090108 = some (.registers (.orW 8 8 9)) := by rfl
example : extended 0 0x2a090508 = none := by rfl
example : extended 0 0x52d00009 = none := by rfl
example : extended 0 0x1a89b7e9 = none := by rfl
example : extended 0 0x12401d6c = none := by rfl

def testFlag (w : Word) (branch : Nat) :=
  let p := VMStamp.provider 0 (fun _ => 0) 0 0
  (Journal.run ⟨[(0,0x7219017f),(4,0x1a8913e9),(8,branch)],[12,16],4,0⟩ p
    {r := fun i => if i == 11 then w else 77} (fun _ => 0)).map (fun y => (y.stop,y.state.r 9))
example : testFlag 128 0x54000041 = some (.exit 16,0) := by rfl
example : testFlag 127 0x54000041 = some (.exit 12,77) := by rfl
example : testFlag 128 0x54000040 = some (.exit 12,0) := by rfl
example : testFlag 127 0x54000040 = some (.exit 16,77) := by rfl
example : condition {r := args 0,zero := some false} true = none := by rfl
example : condition {r := args 0,flags := some (0x80000000,0),wordFlags := true} true = some true := by rfl
example : condition {r := args 0,flags := some (0x80000000,0)} true = some false := by rfl
example : condition {r := args 0,flags := some (0x80000000,0x7fffffff),wordFlags := true} true =
    some true := by rfl

-- TST provides Z only. A signed comparison needs more flags.
example : (Journal.run ⟨[(0,0x7219017f),(4,0x1a89b3e9)],[8],3,0⟩
    (VMStamp.provider 0 (args 0) 0 0) {r := args 0} (buffer 0 0)).isSome = false := by rfl
def extendByte (w : Word) :=
  (Journal.run ⟨[(0,0x13001d6b),(4,0x7100017f),(8,0x1a89b3e9)],[12],4,0⟩
    (VMStamp.provider 0 (args 0) 0 0)
    {r := fun i => if i == 11 then w else 0xabcd0000004d} (buffer 0 0)).map
      (fun y => (y.state.r 11,y.state.r 9))
example : extendByte 0xffffffffffffff7f = some (127,77) := by rfl
example : extendByte 0xffffffffffffff80 = some (0xffffff80,0) := by rfl
example : extendByte 0xffffffffffffffff = some (0xffffffff,0) := by rfl
example : (RegisterOp.eval {r := args 0} (.signedByte 9 31)).map (fun s => s.r 9) =
    some 0 := by rfl

example : testFlag 0xffffffff0000007f 0x54000041 = some (.exit 12,77) := by rfl
def flags (first second branch : Nat) :=
  (Journal.run ⟨[(0,first),(4,second),(8,branch)],[12,16],4,0⟩
    (VMStamp.provider 0 (args 0) 0 0) {r := args 0} (buffer 0 0)).map Journal.Answer.stop
example : flags 0x7100017f 0x7219017f 0x54000042 = none := by rfl
example : flags 0x7219017f 0x7100017f 0x54000040 = some (.exit 12) := by rfl

-- STR then LDRB reads the third byte of the newly written cell.
def storeRead : Text := ⟨0,[(0,0xb9000040),(4,0x3868684b),(8,0xd65f03c0)]⟩
example : logOf (storeRead.run (fun _ => 0) 0 3
    {r := fun | 0 => 0x1234abcd | 2 => 100 | 8 => 2 | _ => 0} []) =
    some [.read 102 0x34,.write 100 0x1234abcd] := by rfl

-- Non-vacuity for either site, including the largest length. No
-- allocation or enumeration of a multi-gigabyte list is required.
def caller (n : Nat) : Regs := fun
  | 20 => ScanLaw.idx n | 26 => 2048 | 29 => 1776 | 31 => 1024 | _ => 0

theorem zeros (a : Word) (n : Nat) :
    View (ByteView.read (fun _ => 0)) a (List.replicate n 0) := by
  induction n generalizing a with
  | zero => trivial
  | succ n ih =>
    rw [List.replicate_succ,View]
    exact ⟨by simp [ByteView.read,ByteView.lane],ih _⟩

theorem live (i : VMStamp.Site) (n : Nat) (small : n < 2^31) :
    Mount.Loan i (caller n) (fun _ => 0) (List.replicate n 0) := by
  have len : (ScanLaw.idx n).toNat = n := ScanLaw.small (by omega)
  have room : VMStamp.Frame (caller n) :=
    ⟨rfl,by change 1024 + 752 < 2^64; decide,by change 1024%16 = 0; decide⟩
  constructor
  · exact room
  · cases i <;> change 0 ≤ (ScanLaw.idx n).toNat ∧
      2048 + (ScanLaw.idx n).toNat < 2^64 ∧ (ScanLaw.idx n).toNat - 0 < 2^31 <;> omega
  · exact (by decide : (2048 : Word) ≠ 0)
  · exact zeros _ _
  · rw [List.length_replicate]
    cases i <;> exact len.symm
  · obtain ⟨slot,status,_⟩ := VMStamp.places room i
    constructor
    · right;right;rw [slot]
      change 1024 + VMStamp.resultOffset i + 4 ≤ 2048
      cases i <;> decide
    · right;right;rw [status]
      change 1024 + VMStamp.statusOffset i + 4 ≤ 2048
      cases i <;> decide

example : Mount.Loan .second (caller 0x7fffffff) (fun _ => 0)
    (List.replicate 0x7fffffff 0) := live _ _ (by decide)

-- A four-byte cell can touch either endpoint without overlap.
example : ByteView.Apart 1660 4 1664 := by unfold ByteView.Apart; decide +kernel
example : ByteView.Apart 1668 4 1664 := by unfold ByteView.Apart; decide +kernel
example : ¬ByteView.Apart 1661 4 1664 := by unfold ByteView.Apart; decide +kernel
example : ¬ByteView.Apart 1667 4 1664 := by unfold ByteView.Apart; decide +kernel
example : ¬Mount.Loan .second (fun i => if i == 26 then 1664 else caller 1 i)
    (fun _ => 0) [0] := by
  intro h
  exact (by unfold ByteView.Apart; decide +kernel : ¬ByteView.Apart 1664 1 1664) h.away.2

-- A full-length suffix with a nonzero cursor and total above 2^31.
def long : Regs := fun
  | 20 => 0x80000002 | 22 => 3 | 23 => 3 | i => caller 0 i

def fill (w : Word) : Journal.Memory := fun _ => w

theorem filled (w : Word) (b : UInt8) (same : ∀ i : Fin 4, ByteView.lane w i.val = b)
    (a : Word) (n : Nat) :
    View (ByteView.read (fill w)) a (List.replicate n b) := by
  induction n generalizing a with
  | zero => trivial
  | succ n ih =>
    rw [List.replicate_succ,View]
    exact ⟨same ⟨a.toNat%4,Nat.mod_lt _ (by decide)⟩,ih _⟩

theorem allBytes (b : UInt8) (go : ¬ScanLaw.stop b) (n : Nat) :
    Prefix.scan (List.replicate (n+1) b) = ⟨n+1,decide (b < 128)⟩ := by
  unfold ScanLaw.stop at go
  induction n with
  | zero => simp [List.replicate_succ,Prefix.scan,Prefix.cat,go]
  | succ n ih =>
    rw [List.replicate_succ,Prefix.scan,ite_eq_right go,ih]
    simp [Prefix.cat,Nat.add_comm 1]

def Longest (i : VMStamp.Site) (w : Word) (b : UInt8) (result : Word) :=
  let xs := List.replicate 0x7fffffff b
  Mount.Loan i long (fill w) xs ∧
    (Prefix.scan xs).count = 0x7fffffff ∧ ScanLaw.packed (Prefix.scan xs) = result

theorem maximal (i : VMStamp.Site) (w : Word) (b : UInt8)
    (go : ¬ScanLaw.stop b) (same : ∀ j : Fin 4, ByteView.lane w j.val = b) :
    Longest i w b (ScanLaw.pack 0x7fffffff (decide (b < 128))) := by
  unfold Longest
  dsimp only
  constructor
  · constructor
    · unfold VMStamp.Frame;decide +kernel
    · cases i <;> unfold VMStamp.Slice <;> decide +kernel
    · exact (by decide : (2048 : Word) ≠ 0)
    · exact filled w b same _ _
    · rw [List.length_replicate];cases i <;> decide +kernel
    · cases i <;> unfold ByteView.Apart <;> decide +kernel
  have endAt : Prefix.scan (List.replicate 0x7fffffff b) =
      ⟨0x7fffffff,decide (b < 128)⟩ := allBytes b go 0x7ffffffe
  rw [endAt]
  exact ⟨rfl,rfl⟩

theorem maximumCases (i : VMStamp.Site) :
    Longest i 0x41414141 65 0xffffffff ∧ Longest i 0x80808080 128 0x7fffffff :=
  ⟨maximal i 0x41414141 65 (by decide) (by decide +kernel),
   maximal i 0x80808080 128 (by decide) (by decide +kernel)⟩

end LeafChecks
