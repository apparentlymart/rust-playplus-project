//! Synth patches and other synth-related information.

use protobuf_core::FieldValue;

use crate::proto::{Repeated, UpdateFromProtobuf, protobuf_struct};

// For synth patches in particular it seems that there's a common patch format
// across Polyend Play+ and Polyend Tracker (and presumably also Polyend Synth,
// but I've not checked).
//
// Since Polyend Tracker has open source firmware, the .proto file for this
// format is actually publicly available and so the following was written to
// generally match the naming used there.

protobuf_struct! {
    /// A synth patch definition.
    pub struct SynthPatch {
        #[1] instrument_type: i32,
        #[2] instrument_type_version: i32,
        #[3] patch_message_version: i32,
        //#[4] reserved1: u32,
        //#[5] reserved2: u32,
        #[6] param_values: Repeated<SynthParamValue>,
        #[7] samples: Repeated<SynthPatchSample>,
        #[8] macros: Repeated<SynthPatchMacro>
        //#[9] sequencer: SynthSequencer // Not used on Play+
    }
    impl {
        /// Opens the file at the given path and attempts to interpret its
        /// content as a synth patch, using [`Self::from_bytes`].
        ///
        /// If you are using [`crate::Project`] then you may prefer to use
        /// [`crate::Project::read_synth_patch`] instead.
        pub fn read_file(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
            let buf = std::fs::read(path)?;
            Self::from_bytes(buf)
        }

        /// Attempts to interpret the given bytes as the content of a synth
        /// patch file.
        pub fn from_bytes(bytes: impl AsRef<[u8]>) -> Result<Self, std::io::Error> {
            let mut ret = Self::default();
            ret.update_from_protobuf(FieldValue::Len(bytes.as_ref()))?;
            Ok(ret)
        }

        /// Returns the instrument type identifier as it's stored in the synth
        /// patch file, with no further interpretation.
        ///
        /// Note that these don't appear to match with the synth engine
        /// selections in [`crate::settings::SynthSlot`].
        pub fn instrument_type_raw(&self) -> i32 {
            self.instrument_type
        }

        /// Returns the instrument version identifier as it's stored in the
        /// synth patch file, with no further interpretation.
        pub fn instrument_type_version_raw(&self) -> i32 {
            self.instrument_type_version
        }

        /// Returns the patch messagbe version as it's stored in the
        /// synth patch file, with no further interpretation.
        ///
        /// If this changes in future then it's possible that the rest of
        /// the assumptions in the implementation of this type would be
        /// invalidated, so this is exposed mainly just for completeness.
        pub fn patch_message_version_raw(&self) -> i32 {
            self.patch_message_version
        }

        /// Returns the various parameter values for the patch.
        ///
        /// The size of the result varies depending on the instrument type,
        /// but should be consistent for a given instrument type. Each one
        /// defines its own meaning for the indices into this array, so
        /// you'll probably need some synth-engine-specific code in order to
        /// make any use of this.
        pub fn param_values(&self) -> &[SynthParamValue] {
            self.param_values.as_ref()
        }

        /// Describes the samples associated with this synth patch.
        pub fn samples(&self) -> &[SynthPatchSample] {
            self.samples.as_ref()
        }

        /// Describes the macros associated with this synth patch.
        pub fn macros(&self) -> &[SynthPatchMacro] {
            self.macros.as_ref()
        }
    }
}

protobuf_struct! {
    /// The value for a synth parameter as stored in a synth patch file.
    pub struct SynthParamValue {
        #[1] float_value: Option<f32>
    }
    impl {
        pub fn as_float(&self) -> Option<f32> {
            self.float_value
        }
    }
}

protobuf_struct! {
    /// A sample associated with a synth patch.
    pub struct SynthPatchSample {
        #[1] file_path: String,
        #[2] format: Option<SynthSampleFormat>
    }
    impl {
        /// The file path selected for the sample.
        pub fn file_path(&self) -> &str {
            &self.file_path
        }

        /// An optional description of the sample format.
        pub fn format(&self) -> Option<&SynthSampleFormat> {
            self.format.as_ref()
        }
    }
}

protobuf_struct! {
    /// The optional format information for a [`SynthPatchSample`].
    pub struct SynthSampleFormat {
        #[1] channels: i32,
        #[2] sample_rate: i32,
        #[3] samples: i32,
        #[4] wave_size: i32
    }
    impl {
        pub fn channels(&self) -> i32 {
            self.channels
        }

        pub fn sample_rate(&self) -> i32 {
            self.sample_rate
        }

        pub fn samples(&self) -> i32 {
            self.samples
        }

        pub fn wave_size(&self) -> i32 {
            self.wave_size
        }
    }
}

protobuf_struct! {
    /// Definition of a macro within a synth patch.
    ///
    /// The macros of a synth patch define the treatment of the eight MIDI
    /// step parameters that would, for normal MIDI use, correspond to CC
    /// values. For synth instruments these can vary parameters of the synth,
    /// as defined in objects of this type.
    pub struct SynthPatchMacro {
        #[1] name: String,
        #[2] bipolar: bool,
        #[3] modifier_count: u32,
        #[4] modifiers: Repeated<SynthPatchMacroParamModifier>
    }
    impl {
        /// The name of the macro as displayed in the UI when setting its value.
        pub fn name(&self) -> &str {
            &self.name
        }

        /// Whether the macro value is bipolar.
        ///
        /// A bipolar parameter can be set to both positive and negative values,
        /// while a unipolar one can only be set to positive values.
        pub fn is_bipolar(&self) -> bool {
            self.bipolar
        }

        /// The parameter modifiers for this macro.
        pub fn modifiers(&self) -> &[SynthPatchMacroParamModifier] {
            // modifiers is always stored at its full capacity, just with
            // meaningless garbage in the messages. We'll ignore any that are
            // beyond the stored modifier count.
            let count = core::cmp::min(self.modifier_count as usize, self.modifiers.len());
            &self.modifiers.as_ref()[..count]
        }
    }
}

protobuf_struct! {
    /// Defines one parameter mapping within a [`SynthPatchMacro`].
    pub struct SynthPatchMacroParamModifier {
        #[1] param_id: i32,
        #[2] amount: f32
    }
    impl {
        /// The identifier of the parameter that would be modified.
        pub fn param_id(&self) -> i32 {
            self.param_id
        }

        /// A modifier for how much the parameter is modified based on the
        /// macro's value.
        pub fn amount(&self) -> f32 {
            self.amount
        }
    }
}

// These sequencer-related items are here because they are included in the
// message schema and some data for them does seem to appear in the files saved
// on Polyend Play+, but in practice they don't seem to actually be used at
// all -- presumably because synth-level sequencing would be redundant on
// Play+ which is a sequencer itself -- and just always get saved with default
// values.
/*
protobuf_struct! {
    /// A sequencer associated with a synth patch.
    pub struct SynthSequencer {
        #[1] config: SynthSequencerConfig,
        #[2] sequence: SynthSequencerSequence
    }
    impl {
    }
}

protobuf_struct! {
    /// Configuration for a [`SynthSequencer`].
    pub struct SynthSequencerConfig {
        #[1] mode: SynthSequencerMode,
        #[2] arp_config: SynthSequencerArpConfig,
        #[3] seq_config: SynthSequencerSeqConfig
    }
    impl {
    }
}

#[repr(u8)]
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SynthSequencerMode {
    Off = 0,
    Arp = 1,
    Seq = 2,
}

protobuf_struct! {
    /// Arpeggiator configuration for a [`SynthSequencer`].
    pub struct SynthSequencerArpConfig {
        #[1] style: SynthSequencerArpStyle,
        #[2] octave_range: i32
    }
    impl {
    }
}

#[repr(u8)]
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SynthSequencerArpStyle {
    Up = 0,
    Down = 1,
    PlayOrder = 2,
    Random = 3,
}

protobuf_struct! {
    /// Sequence configuration for a [`SynthSequencer`].
    pub struct SynthSequencerSeqConfig {
        #[1] root_note: i32,
        #[2] scale_scheme: u64
    }
    impl {
    }
}

protobuf_struct! {
    /// Sequence for a [`SynthSequencer`].
    pub struct SynthSequencerSequence {
        #[1] step_count: u32,
        #[2] steps: Repeated<SynthSequencerStep>,
        #[3] root_note: i32,
        #[4] scale_scheme: i32
    }
    impl {
    }
}

protobuf_struct! {
    /// A step in a [`SynthSequencerSequence`].
    pub struct SynthSequencerStep {
        #[1] note: i32,
        #[2] chord_scheme: Repeated<u64>,
        #[3] length: i32
    }
    impl {
    }
}
*/
