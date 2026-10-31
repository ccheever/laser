import SDscan.Split.HelperIdent.LocalImage
import SShape.DecodeAssembly

/-! [observed] Reuse all unchanged decoder chunks; check only the two changed chunks.
-- @ref LLP 0002.003#34-producers — bounded decoder certificates compose into the exact helper-stage image.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc SPromote.DecodeSound
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block000 : decodePrefix (ImageData.stage1[0]'(by decide +kernel)).toList
    (codeChunks[0]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨0,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block000

theorem block001 : decodePrefix (ImageData.stage1[1]'(by decide +kernel)).toList
    (codeChunks[1]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨1,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block001

theorem block002 : decodePrefix (ImageData.stage1[2]'(by decide +kernel)).toList
    (codeChunks[2]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨2,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block002

theorem block003 : decodePrefix (ImageData.stage1[3]'(by decide +kernel)).toList
    (codeChunks[3]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨3,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block003

theorem block004 : decodePrefix (ImageData.stage1[4]'(by decide +kernel)).toList
    (codeChunks[4]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨4,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block004

theorem block005 : decodePrefix (ImageData.stage1[5]'(by decide +kernel)).toList
    (codeChunks[5]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨5,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block005

theorem block006 : decodePrefix (ImageData.stage1[6]'(by decide +kernel)).toList
    (codeChunks[6]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨6,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block006

theorem block007 : decodePrefix (ImageData.stage1[7]'(by decide +kernel)).toList
    (codeChunks[7]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨7,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block007

theorem block008 : decodePrefix (ImageData.stage1[8]'(by decide +kernel)).toList
    (codeChunks[8]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨8,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block008

theorem block009 : decodePrefix (ImageData.stage1[9]'(by decide +kernel)).toList
    (codeChunks[9]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨9,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block009

theorem block010 : decodePrefix (ImageData.stage1[10]'(by decide +kernel)).toList
    (codeChunks[10]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨10,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block010

theorem block011 : decodePrefix (ImageData.stage1[11]'(by decide +kernel)).toList
    (codeChunks[11]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨11,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block011

theorem block012 : decodePrefix (ImageData.stage1[12]'(by decide +kernel)).toList
    (codeChunks[12]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨12,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block012

theorem block013 : decodePrefix (ImageData.stage1[13]'(by decide +kernel)).toList
    (codeChunks[13]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨13,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block013

theorem block014 : decodePrefix (ImageData.stage1[14]'(by decide +kernel)).toList
    (codeChunks[14]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨14,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block014

theorem block015 : decodePrefix (ImageData.stage1[15]'(by decide +kernel)).toList
    (codeChunks[15]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨15,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block015

theorem block016 : decodePrefix (ImageData.stage1[16]'(by decide +kernel)).toList
    (codeChunks[16]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨16,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block016

theorem block017 : decodePrefix (ImageData.stage1[17]'(by decide +kernel)).toList
    (codeChunks[17]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨17,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block017

theorem block018 : decodePrefix (ImageData.stage1[18]'(by decide +kernel)).toList
    (codeChunks[18]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨18,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block018

theorem block019 : decodePrefix (ImageData.stage1[19]'(by decide +kernel)).toList
    (codeChunks[19]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨19,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block019

theorem block020 : decodePrefix (ImageData.stage1[20]'(by decide +kernel)).toList
    (codeChunks[20]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨20,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block020

theorem block021 : decodePrefix (ImageData.stage1[21]'(by decide +kernel)).toList
    (codeChunks[21]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨21,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block021

theorem block022 : decodePrefix (ImageData.stage1[22]'(by decide +kernel)).toList
    (codeChunks[22]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨22,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block022

theorem block023 : decodePrefix (ImageData.stage1[23]'(by decide +kernel)).toList
    (codeChunks[23]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨23,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block023

theorem block024 : decodePrefix (ImageData.stage1[24]'(by decide +kernel)).toList
    (codeChunks[24]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨24,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block024

theorem block025 : decodePrefix (ImageData.stage1[25]'(by decide +kernel)).toList
    (codeChunks[25]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨25,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block025

theorem block026 : decodePrefix (ImageData.stage1[26]'(by decide +kernel)).toList
    (codeChunks[26]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨26,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block026

theorem block027 : decodePrefix (ImageData.stage1[27]'(by decide +kernel)).toList
    (codeChunks[27]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨27,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block027

theorem block028 : decodePrefix (ImageData.stage1[28]'(by decide +kernel)).toList
    (codeChunks[28]'(by decide +kernel)).toList := by
  apply array_block
  · decide +kernel
  · decide +kernel

theorem block029 : decodePrefix (ImageData.stage1[29]'(by decide +kernel)).toList
    (codeChunks[29]'(by decide +kernel)).toList := by
  apply array_block
  · decide +kernel
  · decide +kernel

theorem block030 : decodePrefix (ImageData.stage1[30]'(by decide +kernel)).toList
    (codeChunks[30]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨30,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block030

theorem block031 : decodePrefix (ImageData.stage1[31]'(by decide +kernel)).toList
    (codeChunks[31]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨31,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block031

theorem block032 : decodePrefix (ImageData.stage1[32]'(by decide +kernel)).toList
    (codeChunks[32]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨32,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block032

theorem block033 : decodePrefix (ImageData.stage1[33]'(by decide +kernel)).toList
    (codeChunks[33]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨33,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block033

theorem block034 : decodePrefix (ImageData.stage1[34]'(by decide +kernel)).toList
    (codeChunks[34]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨34,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block034

theorem block035 : decodePrefix (ImageData.stage1[35]'(by decide +kernel)).toList
    (codeChunks[35]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨35,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block035

theorem block036 : decodePrefix (ImageData.stage1[36]'(by decide +kernel)).toList
    (codeChunks[36]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨36,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block036

theorem block037 : decodePrefix (ImageData.stage1[37]'(by decide +kernel)).toList
    (codeChunks[37]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨37,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block037

theorem block038 : decodePrefix (ImageData.stage1[38]'(by decide +kernel)).toList
    (codeChunks[38]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨38,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block038

theorem block039 : decodePrefix (ImageData.stage1[39]'(by decide +kernel)).toList
    (codeChunks[39]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨39,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block039

theorem block040 : decodePrefix (ImageData.stage1[40]'(by decide +kernel)).toList
    (codeChunks[40]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨40,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block040

theorem block041 : decodePrefix (ImageData.stage1[41]'(by decide +kernel)).toList
    (codeChunks[41]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨41,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block041

theorem block042 : decodePrefix (ImageData.stage1[42]'(by decide +kernel)).toList
    (codeChunks[42]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨42,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block042

theorem block043 : decodePrefix (ImageData.stage1[43]'(by decide +kernel)).toList
    (codeChunks[43]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨43,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block043

theorem block044 : decodePrefix (ImageData.stage1[44]'(by decide +kernel)).toList
    (codeChunks[44]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨44,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block044

theorem block045 : decodePrefix (ImageData.stage1[45]'(by decide +kernel)).toList
    (codeChunks[45]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨45,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block045

theorem block046 : decodePrefix (ImageData.stage1[46]'(by decide +kernel)).toList
    (codeChunks[46]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨46,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block046

theorem block047 : decodePrefix (ImageData.stage1[47]'(by decide +kernel)).toList
    (codeChunks[47]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨47,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block047

theorem block048 : decodePrefix (ImageData.stage1[48]'(by decide +kernel)).toList
    (codeChunks[48]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨48,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block048

theorem block049 : decodePrefix (ImageData.stage1[49]'(by decide +kernel)).toList
    (codeChunks[49]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨49,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block049

theorem block050 : decodePrefix (ImageData.stage1[50]'(by decide +kernel)).toList
    (codeChunks[50]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨50,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block050

theorem block051 : decodePrefix (ImageData.stage1[51]'(by decide +kernel)).toList
    (codeChunks[51]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨51,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block051

theorem block052 : decodePrefix (ImageData.stage1[52]'(by decide +kernel)).toList
    (codeChunks[52]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨52,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block052

theorem block053 : decodePrefix (ImageData.stage1[53]'(by decide +kernel)).toList
    (codeChunks[53]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨53,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block053

theorem block054 : decodePrefix (ImageData.stage1[54]'(by decide +kernel)).toList
    (codeChunks[54]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨54,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block054

theorem block055 : decodePrefix (ImageData.stage1[55]'(by decide +kernel)).toList
    (codeChunks[55]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨55,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block055

theorem block056 : decodePrefix (ImageData.stage1[56]'(by decide +kernel)).toList
    (codeChunks[56]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨56,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block056

theorem block057 : decodePrefix (ImageData.stage1[57]'(by decide +kernel)).toList
    (codeChunks[57]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨57,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block057

theorem block058 : decodePrefix (ImageData.stage1[58]'(by decide +kernel)).toList
    (codeChunks[58]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨58,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block058

theorem block059 : decodePrefix (ImageData.stage1[59]'(by decide +kernel)).toList
    (codeChunks[59]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨59,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block059

theorem block060 : decodePrefix (ImageData.stage1[60]'(by decide +kernel)).toList
    (codeChunks[60]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨60,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block060

theorem block061 : decodePrefix (ImageData.stage1[61]'(by decide +kernel)).toList
    (codeChunks[61]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨61,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block061

theorem block062 : decodePrefix (ImageData.stage1[62]'(by decide +kernel)).toList
    (codeChunks[62]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨62,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block062

theorem block063 : decodePrefix (ImageData.stage1[63]'(by decide +kernel)).toList
    (codeChunks[63]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨63,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block063

theorem block064 : decodePrefix (ImageData.stage1[64]'(by decide +kernel)).toList
    (codeChunks[64]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨64,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block064

theorem block065 : decodePrefix (ImageData.stage1[65]'(by decide +kernel)).toList
    (codeChunks[65]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨65,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block065

theorem block066 : decodePrefix (ImageData.stage1[66]'(by decide +kernel)).toList
    (codeChunks[66]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨66,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block066

theorem block067 : decodePrefix (ImageData.stage1[67]'(by decide +kernel)).toList
    (codeChunks[67]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨67,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block067

theorem block068 : decodePrefix (ImageData.stage1[68]'(by decide +kernel)).toList
    (codeChunks[68]'(by decide +kernel)).toList := by
  have same := unchanged_chunks ⟨68,by decide⟩ (by decide) (by decide)
  rw [same.1,same.2]
  exact SShape.DecodeFacts.block068

theorem tail069 : decodePrefix (tail ImageData.stage1 69) (tail codeChunks 69) := by
  change decodePrefix _ []
  trivial
theorem tail068 : decodePrefix (tail ImageData.stage1 68) (tail codeChunks 68) := by
  rw [tail_cons ImageData.stage1 68 (by decide +kernel),tail_cons codeChunks 68 (by decide +kernel)]
  change decodePrefix _ ((codeChunks[68]'(by decide +kernel)).toList ++ [])
  simpa only [List.append_nil] using
    decodePrefix_append (ImageData.stage1[68]'(by decide +kernel)).toList
      (tail ImageData.stage1 69) (codeChunks[68]'(by decide +kernel)).toList block068
theorem tail067 : decodePrefix (tail ImageData.stage1 67) (tail codeChunks 67) :=
  join ImageData.stage1 codeChunks 67 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block067 tail068
theorem tail066 : decodePrefix (tail ImageData.stage1 66) (tail codeChunks 66) :=
  join ImageData.stage1 codeChunks 66 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block066 tail067
theorem tail065 : decodePrefix (tail ImageData.stage1 65) (tail codeChunks 65) :=
  join ImageData.stage1 codeChunks 65 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block065 tail066
theorem tail064 : decodePrefix (tail ImageData.stage1 64) (tail codeChunks 64) :=
  join ImageData.stage1 codeChunks 64 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block064 tail065
theorem tail063 : decodePrefix (tail ImageData.stage1 63) (tail codeChunks 63) :=
  join ImageData.stage1 codeChunks 63 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block063 tail064
theorem tail062 : decodePrefix (tail ImageData.stage1 62) (tail codeChunks 62) :=
  join ImageData.stage1 codeChunks 62 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block062 tail063
theorem tail061 : decodePrefix (tail ImageData.stage1 61) (tail codeChunks 61) :=
  join ImageData.stage1 codeChunks 61 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block061 tail062
theorem tail060 : decodePrefix (tail ImageData.stage1 60) (tail codeChunks 60) :=
  join ImageData.stage1 codeChunks 60 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block060 tail061
theorem tail059 : decodePrefix (tail ImageData.stage1 59) (tail codeChunks 59) :=
  join ImageData.stage1 codeChunks 59 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block059 tail060
theorem tail058 : decodePrefix (tail ImageData.stage1 58) (tail codeChunks 58) :=
  join ImageData.stage1 codeChunks 58 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block058 tail059
theorem tail057 : decodePrefix (tail ImageData.stage1 57) (tail codeChunks 57) :=
  join ImageData.stage1 codeChunks 57 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block057 tail058
theorem tail056 : decodePrefix (tail ImageData.stage1 56) (tail codeChunks 56) :=
  join ImageData.stage1 codeChunks 56 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block056 tail057
theorem tail055 : decodePrefix (tail ImageData.stage1 55) (tail codeChunks 55) :=
  join ImageData.stage1 codeChunks 55 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block055 tail056
theorem tail054 : decodePrefix (tail ImageData.stage1 54) (tail codeChunks 54) :=
  join ImageData.stage1 codeChunks 54 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block054 tail055
theorem tail053 : decodePrefix (tail ImageData.stage1 53) (tail codeChunks 53) :=
  join ImageData.stage1 codeChunks 53 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block053 tail054
theorem tail052 : decodePrefix (tail ImageData.stage1 52) (tail codeChunks 52) :=
  join ImageData.stage1 codeChunks 52 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block052 tail053
theorem tail051 : decodePrefix (tail ImageData.stage1 51) (tail codeChunks 51) :=
  join ImageData.stage1 codeChunks 51 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block051 tail052
theorem tail050 : decodePrefix (tail ImageData.stage1 50) (tail codeChunks 50) :=
  join ImageData.stage1 codeChunks 50 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block050 tail051
theorem tail049 : decodePrefix (tail ImageData.stage1 49) (tail codeChunks 49) :=
  join ImageData.stage1 codeChunks 49 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block049 tail050
theorem tail048 : decodePrefix (tail ImageData.stage1 48) (tail codeChunks 48) :=
  join ImageData.stage1 codeChunks 48 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block048 tail049
theorem tail047 : decodePrefix (tail ImageData.stage1 47) (tail codeChunks 47) :=
  join ImageData.stage1 codeChunks 47 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block047 tail048
theorem tail046 : decodePrefix (tail ImageData.stage1 46) (tail codeChunks 46) :=
  join ImageData.stage1 codeChunks 46 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block046 tail047
theorem tail045 : decodePrefix (tail ImageData.stage1 45) (tail codeChunks 45) :=
  join ImageData.stage1 codeChunks 45 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block045 tail046
theorem tail044 : decodePrefix (tail ImageData.stage1 44) (tail codeChunks 44) :=
  join ImageData.stage1 codeChunks 44 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block044 tail045
theorem tail043 : decodePrefix (tail ImageData.stage1 43) (tail codeChunks 43) :=
  join ImageData.stage1 codeChunks 43 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block043 tail044
theorem tail042 : decodePrefix (tail ImageData.stage1 42) (tail codeChunks 42) :=
  join ImageData.stage1 codeChunks 42 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block042 tail043
theorem tail041 : decodePrefix (tail ImageData.stage1 41) (tail codeChunks 41) :=
  join ImageData.stage1 codeChunks 41 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block041 tail042
theorem tail040 : decodePrefix (tail ImageData.stage1 40) (tail codeChunks 40) :=
  join ImageData.stage1 codeChunks 40 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block040 tail041
theorem tail039 : decodePrefix (tail ImageData.stage1 39) (tail codeChunks 39) :=
  join ImageData.stage1 codeChunks 39 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block039 tail040
theorem tail038 : decodePrefix (tail ImageData.stage1 38) (tail codeChunks 38) :=
  join ImageData.stage1 codeChunks 38 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block038 tail039
theorem tail037 : decodePrefix (tail ImageData.stage1 37) (tail codeChunks 37) :=
  join ImageData.stage1 codeChunks 37 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block037 tail038
theorem tail036 : decodePrefix (tail ImageData.stage1 36) (tail codeChunks 36) :=
  join ImageData.stage1 codeChunks 36 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block036 tail037
theorem tail035 : decodePrefix (tail ImageData.stage1 35) (tail codeChunks 35) :=
  join ImageData.stage1 codeChunks 35 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block035 tail036
theorem tail034 : decodePrefix (tail ImageData.stage1 34) (tail codeChunks 34) :=
  join ImageData.stage1 codeChunks 34 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block034 tail035
theorem tail033 : decodePrefix (tail ImageData.stage1 33) (tail codeChunks 33) :=
  join ImageData.stage1 codeChunks 33 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block033 tail034
theorem tail032 : decodePrefix (tail ImageData.stage1 32) (tail codeChunks 32) :=
  join ImageData.stage1 codeChunks 32 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block032 tail033
theorem tail031 : decodePrefix (tail ImageData.stage1 31) (tail codeChunks 31) :=
  join ImageData.stage1 codeChunks 31 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block031 tail032
theorem tail030 : decodePrefix (tail ImageData.stage1 30) (tail codeChunks 30) :=
  join ImageData.stage1 codeChunks 30 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block030 tail031
theorem tail029 : decodePrefix (tail ImageData.stage1 29) (tail codeChunks 29) :=
  join ImageData.stage1 codeChunks 29 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block029 tail030
theorem tail028 : decodePrefix (tail ImageData.stage1 28) (tail codeChunks 28) :=
  join ImageData.stage1 codeChunks 28 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block028 tail029
theorem tail027 : decodePrefix (tail ImageData.stage1 27) (tail codeChunks 27) :=
  join ImageData.stage1 codeChunks 27 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block027 tail028
theorem tail026 : decodePrefix (tail ImageData.stage1 26) (tail codeChunks 26) :=
  join ImageData.stage1 codeChunks 26 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block026 tail027
theorem tail025 : decodePrefix (tail ImageData.stage1 25) (tail codeChunks 25) :=
  join ImageData.stage1 codeChunks 25 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block025 tail026
theorem tail024 : decodePrefix (tail ImageData.stage1 24) (tail codeChunks 24) :=
  join ImageData.stage1 codeChunks 24 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block024 tail025
theorem tail023 : decodePrefix (tail ImageData.stage1 23) (tail codeChunks 23) :=
  join ImageData.stage1 codeChunks 23 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block023 tail024
theorem tail022 : decodePrefix (tail ImageData.stage1 22) (tail codeChunks 22) :=
  join ImageData.stage1 codeChunks 22 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block022 tail023
theorem tail021 : decodePrefix (tail ImageData.stage1 21) (tail codeChunks 21) :=
  join ImageData.stage1 codeChunks 21 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block021 tail022
theorem tail020 : decodePrefix (tail ImageData.stage1 20) (tail codeChunks 20) :=
  join ImageData.stage1 codeChunks 20 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block020 tail021
theorem tail019 : decodePrefix (tail ImageData.stage1 19) (tail codeChunks 19) :=
  join ImageData.stage1 codeChunks 19 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block019 tail020
theorem tail018 : decodePrefix (tail ImageData.stage1 18) (tail codeChunks 18) :=
  join ImageData.stage1 codeChunks 18 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block018 tail019
theorem tail017 : decodePrefix (tail ImageData.stage1 17) (tail codeChunks 17) :=
  join ImageData.stage1 codeChunks 17 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block017 tail018
theorem tail016 : decodePrefix (tail ImageData.stage1 16) (tail codeChunks 16) :=
  join ImageData.stage1 codeChunks 16 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block016 tail017
theorem tail015 : decodePrefix (tail ImageData.stage1 15) (tail codeChunks 15) :=
  join ImageData.stage1 codeChunks 15 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block015 tail016
theorem tail014 : decodePrefix (tail ImageData.stage1 14) (tail codeChunks 14) :=
  join ImageData.stage1 codeChunks 14 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block014 tail015
theorem tail013 : decodePrefix (tail ImageData.stage1 13) (tail codeChunks 13) :=
  join ImageData.stage1 codeChunks 13 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block013 tail014
theorem tail012 : decodePrefix (tail ImageData.stage1 12) (tail codeChunks 12) :=
  join ImageData.stage1 codeChunks 12 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block012 tail013
theorem tail011 : decodePrefix (tail ImageData.stage1 11) (tail codeChunks 11) :=
  join ImageData.stage1 codeChunks 11 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block011 tail012
theorem tail010 : decodePrefix (tail ImageData.stage1 10) (tail codeChunks 10) :=
  join ImageData.stage1 codeChunks 10 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block010 tail011
theorem tail009 : decodePrefix (tail ImageData.stage1 9) (tail codeChunks 9) :=
  join ImageData.stage1 codeChunks 9 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block009 tail010
theorem tail008 : decodePrefix (tail ImageData.stage1 8) (tail codeChunks 8) :=
  join ImageData.stage1 codeChunks 8 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block008 tail009
theorem tail007 : decodePrefix (tail ImageData.stage1 7) (tail codeChunks 7) :=
  join ImageData.stage1 codeChunks 7 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block007 tail008
theorem tail006 : decodePrefix (tail ImageData.stage1 6) (tail codeChunks 6) :=
  join ImageData.stage1 codeChunks 6 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block006 tail007
theorem tail005 : decodePrefix (tail ImageData.stage1 5) (tail codeChunks 5) :=
  join ImageData.stage1 codeChunks 5 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block005 tail006
theorem tail004 : decodePrefix (tail ImageData.stage1 4) (tail codeChunks 4) :=
  join ImageData.stage1 codeChunks 4 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block004 tail005
theorem tail003 : decodePrefix (tail ImageData.stage1 3) (tail codeChunks 3) :=
  join ImageData.stage1 codeChunks 3 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block003 tail004
theorem tail002 : decodePrefix (tail ImageData.stage1 2) (tail codeChunks 2) :=
  join ImageData.stage1 codeChunks 2 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block002 tail003
theorem tail001 : decodePrefix (tail ImageData.stage1 1) (tail codeChunks 1) :=
  join ImageData.stage1 codeChunks 1 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block001 tail002
theorem tail000 : decodePrefix (tail ImageData.stage1 0) (tail codeChunks 0) :=
  join ImageData.stage1 codeChunks 0 (by decide +kernel) (by decide +kernel)
    (by decide +kernel) block000 tail001

theorem local_decode : decodePrefix localImage.words localImage.intentions := tail000

#print axioms local_decode
end SDscan.Split.HelperIdent

