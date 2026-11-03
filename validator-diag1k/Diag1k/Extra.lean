import Diag1k.Gather
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Layout Layout.Dscan.SliceG
open SDscan.Split
namespace Diag1k.Extra
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def forcedOrder : Prop := (List.range 940).all (fun i => (order[i]?).getD 940 < 940) = true
def forcedOrder_dec : Decidable forcedOrder := by unfold forcedOrder; infer_instance
def forcedPositions : Prop := (List.range 940).all (fun i => (positions[i]?).getD 940 < 940) = true
def forcedPositions_dec : Decidable forcedPositions := by unfold forcedPositions; infer_instance

def rootGather : Prop := Gather.rootInputs 47 = Gather.root47Literal
def rootGather_dec : Decidable rootGather := by unfold rootGather; infer_instance
def rootResidual : Prop := Gather.rootCheckInputs Gather.root47Literal = true
def rootResidual_dec : Decidable rootResidual := by unfold rootResidual; infer_instance

def demandGather : Prop := Gather.demandInputs 52 = Gather.demand52Literal
def demandGather_dec : Decidable demandGather := by unfold demandGather; infer_instance
def demandResidual : Prop := Gather.demandCheckInputs Gather.demand52Literal = true
def demandResidual_dec : Decidable demandResidual := by unfold demandResidual; infer_instance

def b43Gather : Prop := Gather.blockDecoded ⟨281,74,2424,.unchanged⟩ = Gather.b43Literal
def b43Gather_dec : Decidable b43Gather := by unfold b43Gather; infer_instance

def b906Gather : Prop := Gather.blockDecoded ⟨4254,1,297,.unchanged⟩ = Gather.b906Literal
def b906Gather_dec : Decidable b906Gather := by unfold b906Gather; infer_instance

def b43ForcedReads : Prop := (List.range 74).all (fun k =>
  decide (((pinnedRead (281+k)).getD 0).toNat < 2^32) &&
  decide (((newRead (2424+k)).getD 0).toNat < 2^32)) = true
def b43ForcedReads_dec : Decidable b43ForcedReads := by unfold b43ForcedReads; infer_instance

def masksBridge : Prop := Gather.masks = Gather.masksLiteral
def masksBridge_dec : Decidable masksBridge := by unfold masksBridge; infer_instance

def mask906 : Prop := (Gather.matchingMask Gather.masks ((pinnedRead 4254).getD 0)).isSome = true
def mask906_dec : Decidable mask906 := by unfold mask906; infer_instance

def mask906Pinned : Prop := (Gather.matchingMask Gather.masksLiteral ((pinnedRead 4254).getD 0)).isSome = true
def mask906Pinned_dec : Decidable mask906Pinned := by unfold mask906Pinned; infer_instance

def staticPoolBytes : Prop := ∀ pair ∈ (SDscan.imageAt 4).poolOffsets.zip lexerS3.constants,
  ∀ j : Fin pair.2.bytes.length,
    ((SDscan.imageAt 4).words[(pair.1.offset+j.val)/4]?.getD 0).extractLsb'
      (8*((pair.1.offset+j.val)%4)) 8 = pair.2.bytes[j.val]!
def staticPoolBytes_dec : Decidable staticPoolBytes := by unfold staticPoolBytes; infer_instance

def staticPoolMeta : Prop := ∀ pair ∈ (SDscan.imageAt 4).poolOffsets.zip lexerS3.constants,
  pair.1.name = pair.2.name ∧ pair.1.bytes = pair.2.bytes.length ∧
  pair.1.offset + pair.1.bytes ≤ 4*(SDscan.imageAt 4).words.length ∧
  pair.2.alignment > 0 ∧ pair.1.offset % pair.2.alignment = 0
def staticPoolMeta_dec : Decidable staticPoolMeta := by unfold staticPoolMeta; infer_instance

def staticPoolChunked : Prop := ((SDscan.imageAt 4).poolOffsets.zip lexerS3.constants).all
  (fun pair => pair.2.bytes.zipIdx.all (fun (byte,j) =>
    decide ((SDscan.WordTransport.wordAt 4 ((pair.1.offset+j)/4)).extractLsb'
      (8*((pair.1.offset+j)%4)) 8 = byte))) = true
def staticPoolChunked_dec : Decidable staticPoolChunked := by unfold staticPoolChunked; infer_instance

def rootLinear : Prop := Gather.rootLinear Gather.root47Literal = true
def rootLinear_dec : Decidable rootLinear := by unfold rootLinear; infer_instance

end Diag1k.Extra
