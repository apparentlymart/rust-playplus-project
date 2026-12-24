use protobuf_core::FieldValue;

use crate::proto::{Repeated, UpdateFromProtobuf, protobuf_struct};

protobuf_struct! {
    pub struct Pattern {
        #[1] tracks: Repeated<Track>,
        #[2] tempo: f32
    }
    impl {
        pub fn open_file(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
            let buf = std::fs::read(path)?;
            Self::from_bytes(buf)
        }

        pub fn from_bytes(bytes: impl AsRef<[u8]>) -> Result<Self, std::io::Error> {
            let mut ret = Self::default();
            ret.update_from_protobuf(FieldValue::Len(bytes.as_ref()))?;
            Ok(ret)
        }

        /// Returns [Track] objects representing the currently-selected
        /// variation in each of the 16 tracks, where the first eight are
        /// the sample tracks and the second eight are the synth or MIDI tracks.
        pub fn tracks(&self) -> &[Track] {
            self.tracks.as_ref()
        }

        pub fn tempo(&self) -> f32 {
            self.tempo
        }
    }
}

protobuf_struct! {
    pub struct Track {
        #[1] steps: Repeated<Step>,
        #[2] length: u8,
        #[6] variation_index: u8,
        #[7] swing_percent: u8,
        #[8] play_mode: u32,
        #[9] variations_mask: TrackVariationsMask
    }
    impl {
        pub fn open_file(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
            let buf = std::fs::read(path)?;
            Self::from_bytes(buf)
        }

        pub fn from_bytes(bytes: impl AsRef<[u8]>) -> Result<Self, std::io::Error> {
            let mut ret = Self::default();
            ret.update_from_protobuf(FieldValue::Len(bytes.as_ref()))?;
            Ok(ret)
        }

        pub fn steps(&self) -> &[Step] {
            let count = core::cmp::min(self.length as usize, self.steps.len());
            &self.steps.as_ref()[..count]
        }

        /// Returns any stored steps that are beyond the length of the track.
        ///
        /// These can appear if the track was originally longer and then later
        /// shortened with active steps still present in the now-hidden steps
        /// beyond the track length. The Play/Play+ does not play these but
        /// can reveal them again if you grow the track length.
        pub fn extraneous_steps(&self) -> &[Step] {
            let count = self.length as usize;
            if self.steps.len() <= count {
                return &[];
            }
            &self.steps.as_ref()[count..]
        }

        /// Returns which variation is selected for this track.
        ///
        /// This is only meaningful when the [Track] cane directly from a
        /// [Pattern], in which case the object is describing whichever
        /// variation was active when the project was saved.
        ///
        /// A [Track] loaded directly from a track variation file (with the
        /// ".track" suffix) may or may not reflect the correct variation index,
        /// because in that case it's the filename that's authoritative for the
        /// variation index.
        pub fn variation_index(&self) -> u8 {
            self.variation_index
        }

        pub fn swing_percent(&self) -> u8 {
            self.swing_percent
        }

        pub fn play_mode_raw(&self) -> u32 {
            self.play_mode
        }

        /// Returns a mask of which variation indices are defined for this
        /// track. Variation indices correspond to the 16 columns of the
        /// track when the "Variation" mode is selected for it.
        ///
        /// This is only meaningful when the [Track] came directly from a
        /// [Pattern], describing which other variations are selectable.
        pub fn variations_available(&self) -> TrackVariationsMask {
            self.variations_mask
        }
    }
}

protobuf_struct! {
    pub struct Step {
        #[1] params: StepParams,
        #[2] active: bool,
        #[3] params_mask: u32
    }
    impl {
        pub fn active(&self) -> bool {
            self.active
        }

        /// Returns the parameters of this step interpreted as it would be in
        /// an audio (sample) track, i.e. track indicies 0-7.
        pub fn sample_params(&self) -> SampleStepParams<'_> {
            SampleStepParams { params: &self.params }
        }

        /// Returns the parameters of this step interpreted as it would be in
        /// a MIDI/synth track, i.e. track indicies 8-15.
        pub fn midi_params(&self) -> MidiStepParams<'_> {
            MidiStepParams { params: &self.params }
        }
    }
}

#[derive(Default, Clone, Copy)]
pub struct TrackVariationsMask(u16);

impl TrackVariationsMask {
    /// Returns the set of active variations as a 16-bit mask where bit zero
    /// corresponds to variation index zero, and a set bit represents that
    /// a variation is present.
    pub fn as_u16(self) -> u16 {
        self.0
    }

    /// Returns true if the mask claims that there is a variation at the given
    /// index. Variation indices correspond to the 16 leftmost pads that appear
    /// in a track when the "Variation" mode is selected for it.
    pub fn has_variation(self, idx: u8) -> bool {
        if idx > 15 {
            return false;
        }
        let mask = 1_u16 << idx;
        (self.0 & mask) != 0
    }
}

impl UpdateFromProtobuf for TrackVariationsMask {
    fn update_from_protobuf(&mut self, new_value: FieldValue<&[u8]>) -> Result<(), std::io::Error> {
        let FieldValue::Len(raw) = new_value else {
            return Err(std::io::Error::other("incorrect wire type"));
        };
        if raw.len() != 16 {
            return Err(std::io::Error::other(
                "unexpected track variations mask length",
            ));
        }
        self.0 = raw
            .iter()
            .copied()
            .map(|b| b != 0)
            .enumerate()
            .fold(0, |acc, (idx, set)| acc | ((set as u16) << idx));
        Ok(())
    }
}

impl core::fmt::Debug for TrackVariationsMask {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("TrackVariationsMask")
            .field_with(|f| f.write_fmt(format_args!("{:#018b}", self.0)))
            .finish()
    }
}

#[derive(Debug, Clone, Copy)]
struct StepParams(pub [u16; 22]);

impl Default for StepParams {
    fn default() -> Self {
        Self([0; 22])
    }
}

impl UpdateFromProtobuf for StepParams {
    fn update_from_protobuf(&mut self, new_value: FieldValue<&[u8]>) -> Result<(), std::io::Error> {
        let FieldValue::Len(raw) = new_value else {
            return Err(std::io::Error::other("incorrect wire type"));
        };
        let bytes: [u8; 44] = raw
            .try_into()
            .map_err(|_| std::io::Error::other("unexpected step parameters length"))?;
        for (i, slot) in self.0.iter_mut().enumerate() {
            let pair = &bytes[i * 2..i * 2 + 2];
            let pair: [u8; 2] = pair.try_into().unwrap();
            *slot = u16::from_le_bytes(pair);
        }
        Ok(())
    }
}

trait FromRawStepParam {
    fn from_raw_step_param(raw: u16) -> Self;
}

macro_rules! step_params_struct {
    {
        $( #[$attr:meta] )*
        $vis:vis struct $name:ident {
            $(
                #[$fnum:literal] $fname:ident : $fty:ty
            ),*
        }
    } => {
        $( #[$attr] )*
        #[derive(Debug, Clone)]
        $vis struct $name<'a> {
            params: &'a StepParams,
        }
        impl<'a> $name<'a> {
            $(
                pub fn $fname(&self) -> $fty {
                    <$fty as FromRawStepParam>::from_raw_step_param(self.params.0[$fnum])
                }
            )*
        }
    };
}

step_params_struct! {
    /// The parameters for a [`Step`] interpreted as appropriate for an audio
    /// (sample) track, i.e. track indices 0 through 7.
    pub struct SampleStepParams {
        #[0] volume: u16,
        #[1] panning: i16,
        #[2] filter_cutoff: i16,
        #[3] filter_resonance: u16,
        #[4] bit_depth: u8,
        #[5] overdrive: u16,
        #[6] note: u8,
        #[7] delay_send: u16,
        #[8] reverb_send: u16,
        #[9] sample_idx: u16,
        #[10] sample_start: u16,
        #[11] sample_end: u16,
        #[12] micro_tune: i16,
        #[13] sample_attack: u16,
        #[14] sample_decay: u16,
        #[15] sample_folder_idx: u16,
        #[16] repeat_type: RepeatType,
        #[17] repeat_grid: RepeatGrid,
        #[18] chance_type: ChanceTypeSelection,
        #[19] chance_action: ChanceAction,
        #[20] main_move: i16, // TODO: Confirm if these last two are actually correct
        #[21] micro_move: i16
    }
}

step_params_struct! {
    /// The parameters for a [`Step`] interpreted as appropriate for a MIDI/synth
    /// track, i.e. track indices 8 through 15.
    pub struct MidiStepParams {
        #[0] velocity: u8,
        #[1] note_length: u16,
        #[2] cc74: u8,
        #[3] cc71: u8,
        #[4] cc13: u8,
        #[5] cc12: u8,
        #[6] note: u8,
        #[7] cc19: u8,
        #[8] cc17: u8,
        #[9] channel: u8,
        #[10] chord: MidiChordType,
        // 11 intentionally skipped because it doesn't seem to be used?
        #[12] pitch_bend: i16,
        #[13] cc22: u8,
        #[14] cc75: u8,
        #[15] program: u8,
        #[16] repeat_type: RepeatType,
        #[17] repeat_grid: RepeatGrid,
        #[18] chance_type: ChanceTypeSelection,
        #[19] chance_action: ChanceAction,
        #[20] main_move: i16, // TODO: Confirm if these last two are actually correct
        #[21] micro_move: i16
    }
}

impl FromRawStepParam for u16 {
    fn from_raw_step_param(raw: u16) -> Self {
        raw
    }
}

impl FromRawStepParam for i16 {
    fn from_raw_step_param(raw: u16) -> Self {
        raw as i16
    }
}

impl FromRawStepParam for u8 {
    fn from_raw_step_param(raw: u16) -> Self {
        raw as u8
    }
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum RepeatType {
    Off = 0,
    Straight = 1,
    Fade = 2,
    Raise = 3,
    Pong = 4,
    ArpDown = 5,
    ArpUp = 6,
    Tank = 7,
    Alien = 8,
    Echo = 9,
    YourCrush = 10,
    Glitter = 11,
    Effectron = 12,
    ToAndFrom = 13,
    RoundTrip = 14,
    Octaves = 15,
    GameOver = 16,
    DownAndUp = 17,
}

impl FromRawStepParam for RepeatType {
    fn from_raw_step_param(raw: u16) -> Self {
        if raw > 17 {
            return RepeatType::Off;
        }
        // Safety: We checked for valid range above
        unsafe { core::mem::transmute(raw as u8) }
    }
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum RepeatGrid {
    TwoHitOneStep = 0,
    ThreeHitOneStep = 1,
    FourHitOneStep = 2,
    EightHitOneStep = 3,
    ThreeHitFourStep = 4,
    FourHitFourStep = 5,
    SixHitFourStep = 6,
    EightHitFourStep = 7,
    SixteenHitFourStep = 8,
    TwoHitEightStep = 9,
    ThreeHitEightStep = 10,
    FourHitEightStep = 11,
    SixHitHeightStep = 12,
    EightHitEightStep = 13,
    SixteenHitEightStep = 14,
    ThirtyTwoHitEightStep = 15,
}

impl FromRawStepParam for RepeatGrid {
    fn from_raw_step_param(raw: u16) -> Self {
        if raw > 15 {
            return RepeatGrid::TwoHitOneStep;
        }
        // Safety: We checked for valid range above
        unsafe { core::mem::transmute(raw as u8) }
    }
}

/// A direct representation of the Chance types selectable using the Chance
/// encoder on the Polyend Play/Play+.
///
/// [`ChanceType`] provides a possibly-more-helpful representation of chance
/// type which you can convert to using [`ChanceTypeSelection::as_chance_type`].
#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ChanceTypeSelection {
    Always = 0,
    Percent90 = 1,
    Percent80 = 2,
    Percent70 = 3,
    Percent60 = 4,
    Percent50 = 5,
    Percent40 = 6,
    Percent30 = 7,
    Percent20 = 8,
    Percent10 = 9,
    GroupWithLast = 10,
    Play1Skip1 = 11,
    Play1Skip2 = 12,
    Play1Skip3 = 13,
    Play1Skip4 = 14,
    Play2Skip1 = 15,
    Play2Skip2 = 16,
    Play2Skip3 = 17,
    Play2Skip4 = 18,
    Play3Skip1 = 19,
    Play3Skip2 = 20,
    Play3Skip3 = 21,
    Play3Skip4 = 22,
    Play4Skip1 = 23,
    Play4Skip2 = 24,
    Play4Skip3 = 25,
    Play4Skip4 = 26,
    Skip1Play1 = 27,
    Skip1Play2 = 28,
    Skip1Play3 = 29,
    Skip1Play4 = 30,
    Skip2Play1 = 31,
    Skip2Play2 = 32,
    Skip2Play3 = 33,
    Skip2Play4 = 34,
    Skip3Play1 = 35,
    Skip3Play2 = 36,
    Skip3Play3 = 37,
    Skip3Play4 = 38,
    Skip4Play1 = 39,
    Skip4Play2 = 40,
    Skip4Play3 = 41,
    Skip4Play4 = 42,
}

impl ChanceTypeSelection {
    /// Converts to the possibly-more-helpful representation [`ChanceType`].
    pub fn as_chance_type(self) -> ChanceType {
        match self {
            ChanceTypeSelection::Always => ChanceType::Always,
            ChanceTypeSelection::Percent90 => ChanceType::Percent(90),
            ChanceTypeSelection::Percent80 => ChanceType::Percent(80),
            ChanceTypeSelection::Percent70 => ChanceType::Percent(70),
            ChanceTypeSelection::Percent60 => ChanceType::Percent(60),
            ChanceTypeSelection::Percent50 => ChanceType::Percent(50),
            ChanceTypeSelection::Percent40 => ChanceType::Percent(40),
            ChanceTypeSelection::Percent30 => ChanceType::Percent(30),
            ChanceTypeSelection::Percent20 => ChanceType::Percent(20),
            ChanceTypeSelection::Percent10 => ChanceType::Percent(10),
            ChanceTypeSelection::GroupWithLast => ChanceType::GroupWithLast,
            ChanceTypeSelection::Play1Skip1 => ChanceType::PlaySkip { play: 1, skip: 1 },
            ChanceTypeSelection::Play1Skip2 => ChanceType::PlaySkip { play: 1, skip: 2 },
            ChanceTypeSelection::Play1Skip3 => ChanceType::PlaySkip { play: 1, skip: 3 },
            ChanceTypeSelection::Play1Skip4 => ChanceType::PlaySkip { play: 1, skip: 4 },
            ChanceTypeSelection::Play2Skip1 => ChanceType::PlaySkip { play: 2, skip: 1 },
            ChanceTypeSelection::Play2Skip2 => ChanceType::PlaySkip { play: 2, skip: 2 },
            ChanceTypeSelection::Play2Skip3 => ChanceType::PlaySkip { play: 2, skip: 3 },
            ChanceTypeSelection::Play2Skip4 => ChanceType::PlaySkip { play: 2, skip: 4 },
            ChanceTypeSelection::Play3Skip1 => ChanceType::PlaySkip { play: 3, skip: 1 },
            ChanceTypeSelection::Play3Skip2 => ChanceType::PlaySkip { play: 3, skip: 2 },
            ChanceTypeSelection::Play3Skip3 => ChanceType::PlaySkip { play: 3, skip: 3 },
            ChanceTypeSelection::Play3Skip4 => ChanceType::PlaySkip { play: 3, skip: 4 },
            ChanceTypeSelection::Play4Skip1 => ChanceType::PlaySkip { play: 4, skip: 1 },
            ChanceTypeSelection::Play4Skip2 => ChanceType::PlaySkip { play: 4, skip: 2 },
            ChanceTypeSelection::Play4Skip3 => ChanceType::PlaySkip { play: 4, skip: 3 },
            ChanceTypeSelection::Play4Skip4 => ChanceType::PlaySkip { play: 4, skip: 4 },
            ChanceTypeSelection::Skip1Play1 => ChanceType::SkipPlay { skip: 1, play: 1 },
            ChanceTypeSelection::Skip1Play2 => ChanceType::SkipPlay { skip: 1, play: 2 },
            ChanceTypeSelection::Skip1Play3 => ChanceType::SkipPlay { skip: 1, play: 3 },
            ChanceTypeSelection::Skip1Play4 => ChanceType::SkipPlay { skip: 1, play: 4 },
            ChanceTypeSelection::Skip2Play1 => ChanceType::SkipPlay { skip: 2, play: 1 },
            ChanceTypeSelection::Skip2Play2 => ChanceType::SkipPlay { skip: 2, play: 2 },
            ChanceTypeSelection::Skip2Play3 => ChanceType::SkipPlay { skip: 2, play: 3 },
            ChanceTypeSelection::Skip2Play4 => ChanceType::SkipPlay { skip: 2, play: 4 },
            ChanceTypeSelection::Skip3Play1 => ChanceType::SkipPlay { skip: 3, play: 1 },
            ChanceTypeSelection::Skip3Play2 => ChanceType::SkipPlay { skip: 3, play: 2 },
            ChanceTypeSelection::Skip3Play3 => ChanceType::SkipPlay { skip: 3, play: 3 },
            ChanceTypeSelection::Skip3Play4 => ChanceType::SkipPlay { skip: 3, play: 4 },
            ChanceTypeSelection::Skip4Play1 => ChanceType::SkipPlay { skip: 4, play: 1 },
            ChanceTypeSelection::Skip4Play2 => ChanceType::SkipPlay { skip: 4, play: 2 },
            ChanceTypeSelection::Skip4Play3 => ChanceType::SkipPlay { skip: 4, play: 3 },
            ChanceTypeSelection::Skip4Play4 => ChanceType::SkipPlay { skip: 4, play: 4 },
        }
    }
}

impl FromRawStepParam for ChanceTypeSelection {
    fn from_raw_step_param(raw: u16) -> Self {
        if raw > 42 {
            return ChanceTypeSelection::Always;
        }
        // Safety: We checked for valid range above
        unsafe { core::mem::transmute(raw as u8) }
    }
}

/// A more general representation of [`ChanceTypeSelection`] that represents
/// the various selections in a more systematic way that might be easier to
/// handle for certain situations.
///
/// The [`ChanceTypeSelection`] representation is just a flat list of options,
/// but subsets of them form patterns that we can describe together as a
/// single variant with parameters so it's easier to handle them using `match`.
/// However, that does mean that this type can potentially represent values
/// that [`ChanceTypeSelection`] could not represent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChanceType {
    Always,
    Percent(u8),
    GroupWithLast,
    PlaySkip { play: u8, skip: u8 },
    SkipPlay { skip: u8, play: u8 },
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ChanceAction {
    PlayStep = 0,
    RndSample = 1,
    RndNote = 2,
    RndOctaveUp = 3,
    RndMicrotune = 4,
    RndCutoff = 5,
    RndRepeat = 6,
    RndSampleStart = 7,
    RndSampleEnd = 8,
    Humanize = 9,
}

impl FromRawStepParam for ChanceAction {
    fn from_raw_step_param(raw: u16) -> Self {
        if raw > 9 {
            return ChanceAction::PlayStep;
        }
        // Safety: We checked for valid range above
        unsafe { core::mem::transmute(raw as u8) }
    }
}

#[repr(u8)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MidiChordType {
    None = 0,
    Power4th = 1,
    Power5th = 2,
    Major = 3,
    Minor = 4,
    Dim = 5,
    Aug = 6,
    Sus2 = 7,
    Sus4 = 8,
    Maj6th = 9,
    Min6th = 10,
    Maj7th = 11,
    Min7th = 12,
    MinMaj7 = 13,
    Dom7th = 14,
    Maj9th = 15,
    Min9th = 16,
    Maj11th = 17,
    Min11th = 18,
    Maj13th = 19,
    Min13th = 20,
}

impl FromRawStepParam for MidiChordType {
    fn from_raw_step_param(raw: u16) -> Self {
        if raw > 20 {
            return MidiChordType::None;
        }
        // Safety: We checked for valid range above
        unsafe { core::mem::transmute(raw as u8) }
    }
}
