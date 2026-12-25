//! Representation of a project's main settings.
//!
//! These are the customizable parameters that affect the whole project, rather
//! than affecting just a single pattern, track, step, or sample.

use protobuf_core::FieldValue;

use crate::proto::{Repeated, UpdateFromProtobuf, protobuf_struct};

protobuf_struct! {
    /// The main settings for a project.
    pub struct Settings {
        #[2] project_name: String,
        #[12] project_dir: String,
        #[13] scale_type: u32,
        #[14] scale_root: u32,
        #[16] tempo: f32,
        #[18] master_volume_db: i32,
        #[20] scale_filter: bool,
        #[24] midi_cc_mappings: Repeated<MidiCcMapping>,
        // TODO: Repeated<T> doesn't currently support types whose encoding
        // is "packed", meaning that it appears as just a single "Len" field
        // with all of the encoded values concatenated together in it. Not
        // sure yet how best to handle that since it requires handling "Len"
        // differently depending on whether T is a type eligible for packing
        // or not, and we're already relying on its handling of ineligible
        // tupes for midi_cc_mappings and synth_slots. Maybe it's best to
        // just add a separate RepeatedMaybePacked type for that?
        //#[26] reverb_params: Repeated<i32>,
        //#[27] delay_params: Repeated<i32>,
        //#[26] something_params: Repeated<i32>,
        //#[29] limiter_params: Repeated<i32>,
        #[31] synth_slots: Repeated<SynthSlot>
    }
    impl {
        /// Opens the file at the given path and attempts to interpret its
        /// content as project settings, using [`Self::from_bytes`].
        ///
        /// If you are using [`crate::Project`] then you may prefer to use
        /// [`crate::Project::read_settings`] instead.
        pub fn read_file(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
            let buf = std::fs::read(path)?;
            Self::from_bytes(buf)
        }

        /// Attempts to interpret the given bytes as the content of a project
        /// settings file.
        pub fn from_bytes(bytes: impl AsRef<[u8]>) -> Result<Self, std::io::Error> {
            let mut ret = Self::default();
            ret.update_from_protobuf(FieldValue::Len(bytes.as_ref()))?;
            Ok(ret)
        }

        /// Returns the name of the project as specified when saving it.
        pub fn project_name(&self) -> &str {
            &self.project_name
        }

        /// Returns the path to the directory where the project was originally
        /// saved.
        ///
        /// Note that projects can potentially be moved around on the SD card
        /// after they are saved without this field getting updated, and several
        /// of the example projects included in the initial SD card image have
        /// stale values in this field.
        pub fn project_dir(&self) -> &str {
            &self.project_dir
        }

        /// Returns the scale that was selected for the project.
        ///
        /// If [`Self::scale_filter`] returns true then the device also forces
        /// all steps to play notes from this scale, pushing any mismatching
        /// steps to the nearest note.
        pub fn scale(&self) -> Scale {
            let typ: ScaleType = self.scale_type.try_into().unwrap_or(ScaleType::Chromatic);
            let root: ScaleRootNote = self.scale_root.try_into().unwrap_or(ScaleRootNote::C);
            Scale { typ, root }
        }

        /// Indicates whether "scale filtering" is enabled, which means that
        /// the device forces all steps to play notes only from the scale
        /// returned by [`Self::scale`].
        pub fn scale_filter(&self) -> bool {
            self.scale_filter
        }


        /// Returns the raw representation of the scale type returned in
        /// [`Self::scale`].
        pub fn scale_type_raw(&self) -> u32 {
            self.scale_type
        }

        /// Returns the raw representation of the scale root note returned in
        /// [`Self::scale`].
        pub fn scale_root_raw(&self) -> u32 {
            self.scale_root
        }

        /// Returns the main tempo for the project, in beats per minute.
        pub fn tempo(&self) -> f32 {
            self.tempo
        }

        /// Returns the master volume setting for the project, in decibels.
        pub fn master_volume_db(&self) -> i32 {
            self.master_volume_db
        }

        /// Returns all of the MIDI CC mappings defined for this project, which
        /// determine which controls will be adjusted by some of the parameters
        /// on a MIDI step.
        pub fn midi_cc_mappings(&self) -> &[MidiCcMapping] {
            self.midi_cc_mappings.as_ref()
        }

        /// Returns the configurations for the synth slots used in this project.
        pub fn synth_slots(&self) -> &[SynthSlot] {
            self.synth_slots.as_ref()
        }
    }
}

protobuf_struct! {
    /// The CC mapping for a specific MIDI channel.
    pub struct MidiCcMapping {
        #[1] bytes: MidiCcMappingBytes
    }
    impl {
        /// Returns a raw representation of the mapped controls as an 8-element
        /// byte array where each element represents one of the control
        /// selections.
        ///
        /// The other methods of this type whose names end in `_cc` each return
        /// one of the elements of this slice, reflecting the mapping for the
        /// corresponding parameter in a step in a MIDI track.
        pub fn mapped_controls(&self) -> &[u8; 8] {
            &self.bytes.0
        }

        /// Returns the control number associated with the "Filter Cutoff" knob.
        pub fn filter_cutoff_cc(&self) -> u8 {
            self.bytes.0[0]
        }

        /// Returns the control number associated with the "Filter Resonance" knob.
        pub fn filter_resonance_cc(&self) -> u8 {
            self.bytes.0[1]
        }

        /// Returns the control number associated with the "Sample Attack" knob.
        pub fn sample_attack_cc(&self) -> u8 {
            self.bytes.0[2]
        }

        /// Returns the control number associated with the "Sample Decay" knob.
        pub fn sample_decay_cc(&self) -> u8 {
            self.bytes.0[3]
        }

        /// Returns the control number associated with the "Reverb Send" knob.
        pub fn reverb_send_cc(&self) -> u8 {
            self.bytes.0[4]
        }

        /// Returns the control number associated with the "Delay Send" knob.
        pub fn delay_send_cc(&self) -> u8 {
            self.bytes.0[5]
        }

        /// Returns the control number associated with the "Overdrive" knob.
        pub fn overdrive_cc(&self) -> u8 {
            self.bytes.0[6]
        }

        /// Returns the control number associated with the "Bit Depth" knob.
        pub fn bit_depth_cc(&self) -> u8 {
            self.bytes.0[7]
        }
    }
}

#[derive(Debug, Default, Clone)]
struct MidiCcMappingBytes(pub [u8; 8]);

impl UpdateFromProtobuf for MidiCcMappingBytes {
    fn update_from_protobuf(&mut self, new_value: FieldValue<&[u8]>) -> Result<(), std::io::Error> {
        let FieldValue::Len(raw) = new_value else {
            return Err(std::io::Error::other("incorrect wire type"));
        };
        self.0 = raw
            .try_into()
            .map_err(|_| std::io::Error::other("unexpected CC mapping length"))?;
        Ok(())
    }
}

protobuf_struct! {
    /// The settings for one of the project's synthesizer slots.
    pub struct SynthSlot {
        #[1] gain_db: f32,
        #[2] polyphony: u8,
        #[3] engine_id: i32,
        #[4] panning: f32,
        #[5] preset_name: String
    }
    impl {
        /// The raw representation of the synth engine selected in this slot.
        ///
        /// TODO: Add a non-raw accessor which uses an enum of all of the
        /// currently-known synth engines.
        pub fn engine_id_raw(&self) -> i32 {
            self.engine_id
        }

        /// The name of the patch preset that's selected in this slot.
        pub fn preset_name(&self) -> &str {
            &self.preset_name
        }

        /// Returns the number of notes of polyphony that are assigned to
        /// this synth slot.
        pub fn polyphony(&self) -> u8 {
            self.polyphony
        }

        /// Returns the gain value for this synth slot, in decibels.
        pub fn gain_db(&self) -> f32 {
            self.gain_db
        }

        /// Returns the panning of this synth slot, from -100.0 at full left
        /// to +100.0 at full right, with zero representing the center.
        pub fn panning(&self) -> f32 {
            self.panning
        }
    }
}

/// A scale selectable from the project settings menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scale {
    typ: ScaleType,
    root: ScaleRootNote,
}

impl core::fmt::Display for Scale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{} {}", self.root, self.typ))
    }
}

impl Scale {
    /// Constructs a new [`Scale`] with the given root note and scale type.
    pub fn new(root: ScaleRootNote, typ: ScaleType) -> Self {
        Self { typ, root }
    }

    /// Returns the scale type.
    pub fn typ(&self) -> ScaleType {
        self.typ
    }

    /// Returns the root note of the scale.
    pub fn root(&self) -> ScaleRootNote {
        self.root
    }
}

/// All of the known scale types supported by Play+.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleType {
    Chromatic = 0,
    Minor = 1,
    Major = 2,
    Dorian = 3,
    LyndianMajor = 4,
    LyndianMinor = 5,
    Locrian = 6,
    Phrygian = 7,
    PhrygianDominant = 8,
    Mixolydian = 9,
    MelodicMinor = 10,
    HarmonicMinor = 11,
    BeBopMajor = 12,
    BeBopDorian = 13,
    BeBopMixolydian = 14,
    BluesMinor = 15,
    BluesMajor = 16,
    PentatonicMinor = 17,
    PentatonicMajor = 18,
    Ukrainian = 20,
    Marva = 21,
    Todi = 22,
    WholeTone = 23,
    Diminish = 24,
    SuperLocrian = 25,
    Hirajoshi = 26,
    InSen = 27,
    Yo = 28,
    Iwato = 29,
    WholeHalf = 30,
    Kumoi = 31,
    Overtone = 32,
    DoubleHarmonic = 33,
    Indian = 34,
    GypsyMinor = 35,
    NeapolitanMajor = 36,
    NeapolitanMinor = 37,
    Enigmatic = 38,
}

impl TryFrom<u32> for ScaleType {
    type Error = ();

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value > 38 {
            return Err(());
        }
        // Safety: We checked above that the given value is in range
        Ok(unsafe { core::mem::transmute(value as u8) })
    }
}

impl core::fmt::Display for ScaleType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ScaleType::Chromatic => "Chromatic",
            ScaleType::Minor => "Minor",
            ScaleType::Major => "Major",
            ScaleType::Dorian => "Dorian",
            ScaleType::LyndianMajor => "Lyndian Major",
            ScaleType::LyndianMinor => "Lyndian Minor",
            ScaleType::Locrian => "Locrian",
            ScaleType::Phrygian => "Phrygian",
            ScaleType::PhrygianDominant => "Phrygian Dominant",
            ScaleType::Mixolydian => "Mixolydian",
            ScaleType::MelodicMinor => "Melodic Minor",
            ScaleType::HarmonicMinor => "Harmonic Minor",
            ScaleType::BeBopMajor => "BeBop Major",
            ScaleType::BeBopDorian => "BeBop Dorian",
            ScaleType::BeBopMixolydian => "BeBop Mixolydian",
            ScaleType::BluesMinor => "Blues Minor",
            ScaleType::BluesMajor => "Blues Major",
            ScaleType::PentatonicMinor => "Pentatonic Minor",
            ScaleType::PentatonicMajor => "Pentatonic Major",
            ScaleType::Ukrainian => "Ukrainian",
            ScaleType::Marva => "Marva",
            ScaleType::Todi => "Todi",
            ScaleType::WholeTone => "Whole Tone",
            ScaleType::Diminish => "Diminish",
            ScaleType::SuperLocrian => "Super Locrian",
            ScaleType::Hirajoshi => "Hirajoshi",
            ScaleType::InSen => "In Sen",
            ScaleType::Yo => "Yo",
            ScaleType::Iwato => "Iwato",
            ScaleType::WholeHalf => "Whole Half",
            ScaleType::Kumoi => "Kumoi",
            ScaleType::Overtone => "Overtone",
            ScaleType::DoubleHarmonic => "Double Harmonic",
            ScaleType::Indian => "Indian",
            ScaleType::GypsyMinor => "Gypsy Minor",
            ScaleType::NeapolitanMajor => "Neapolitan Major",
            ScaleType::NeapolitanMinor => "Neapolitan Minor",
            ScaleType::Enigmatic => "Enigmatic",
        })
    }
}

/// All of the root notes that can be selected for a [`Scale`].
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleRootNote {
    C = 0,
    CSharp = 1,
    D = 2,
    DSharp = 3,
    E = 4,
    F = 5,
    FSharp = 6,
    G = 7,
    GSharp = 8,
    A = 9,
    ASharp = 10,
    B = 11,
}

impl TryFrom<u32> for ScaleRootNote {
    type Error = ();

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value > 11 {
            return Err(());
        }
        // Safety: We checked above that the given value is in range
        Ok(unsafe { core::mem::transmute(value as u8) })
    }
}

impl core::fmt::Display for ScaleRootNote {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ScaleRootNote::C => "C",
            ScaleRootNote::CSharp => "C♯",
            ScaleRootNote::D => "D",
            ScaleRootNote::DSharp => "D♯",
            ScaleRootNote::E => "E",
            ScaleRootNote::F => "F",
            ScaleRootNote::FSharp => "F♯",
            ScaleRootNote::G => "G",
            ScaleRootNote::GSharp => "G♯",
            ScaleRootNote::A => "A",
            ScaleRootNote::ASharp => "A♯",
            ScaleRootNote::B => "B",
        })
    }
}
