//! Representation of patterns, tracks, and steps.
//!
//! The concepts represented in this module describe the main music data in a
//! project. The system is heirarchical with the following concepts:
//!
//! - A _pattern_ is the top-level container, and each project can contain up
//!   to 128 distinct projects with indices 0 through 127. These correspond to
//!   the 128 buttons in the 16 by 8 grid of the "Patterns" view.
//!
//!    Each pattern is stored in its own file, and represented in this library
//!    by [`Pattern`].
//!
//! - Each pattern has 16 _track slots_ numbered 0 through 15, where the first
//!   half (0 through 7) contain audio (i.e. sample-based) tracks, and the
//!   second half (8 through 15) contain MIDI/Synth tracks.
//!
//!    Each track slot has the data for a single track loaded into it, but
//!    the "Variation" view on the Play/Play+ grid allows switching between
//!    a selection of different tracks in each slot that are called
//!    "variations", described later.
//!
//!    The track that's currently active in each of the track slots is described
//!    by the result of [`Pattern::tracks`].
//!
//! - A _track_ corresponds to a horizontal row of music events on the
//!   Play/Play+ grid.
//!
//!     Each track slot can have up to 16 different tracks that are called
//!     _variations_. Only the currently-selected variation in each track slot
//!     is directly accessible through a [`Pattern`] object, and so to access
//!     other variations you'll need to use
//!     [`super::Project::read_variation_track`].
//!
//!     Each track is stored in its own file, and represented in this library
//!     by [`Track`].
//!
//! - Each track has up to 64 _steps_ which can call for either a sample to be
//!   played or for MIDI events to be generated depending on which track slot
//!   the track belongs to.
//!
//!     During playback, the steps are visited in an order decided by the
//!     track's play mode ([`Track::play_mode`]) at a rate decided by the
//!     track's play speed ([`Track::play_speed`]), which is a fraction of
//!     the project's main tempo.
//!
//!     A step can either be active or inactive. Inactive steps cause no event
//!     at all and so all of their settings are irrelevant.
//!
//!     Steps are stored inside the track they belong to, and represented in
//!     this library by [`Step`]. However, that's just an abstract container
//!     for all steps, and so you'll need to access the main parameters of the
//!     step differently depending on what kind of track it belongs to:
//!
//!     - For tracks in audio track slots (0-7), use [`Step::sample_params`]
//!       to obtain a [`SampleStepParams`] object.
//!     - For tracks in MIDI/synth track slots (8-15), use [`Step::midi_params`]
//!       to obtain a [`MidiStepParams`] object.
//!
//! The other types in this package represent the range of various fields
//! belonging to the main types described above.
use protobuf_core::FieldValue;

use crate::proto::{Repeated, UpdateFromProtobuf, protobuf_struct};

protobuf_struct! {
    /// One of up to 128 patterns visible on the "Patterns" view on the
    /// Play/Play+ grid.
    ///
    /// Refer to the module-level documentation for more information on how
    /// the "pattern" concept participates in the Play/Play+ music data model.
    pub struct Pattern {
        #[1] tracks: Repeated<Track>,
        #[2] tempo: f32
    }
    impl {
        /// Opens the file at the given path and attempts to interpret its
        /// content as a pattern, using [`Self::from_bytes`].
        ///
        /// If you are using [`crate::Project`] then you may prefer to use
        /// [`crate::Project::read_pattern`] instead.
        pub fn read_file(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
            let buf = std::fs::read(path)?;
            Self::from_bytes(buf)
        }

        /// Attempts to interpret the given bytes as the content of a pattern
        /// file.
        pub fn from_bytes(bytes: impl AsRef<[u8]>) -> Result<Self, std::io::Error> {
            let mut ret = Self::default();
            ret.update_from_protobuf(FieldValue::Len(bytes.as_ref()))?;
            Ok(ret)
        }

        /// Returns [Track] objects representing the currently-selected
        /// variation in each of the 16 track slots, where the first eight are
        /// the sample tracks and the second eight are the synth or MIDI tracks.
        ///
        /// Note that the pattern object actually contains a full copy of
        /// whatever variation tracks were active in each slot when the project
        /// was saved, and this function returns those copies rather than the
        /// variation tracks themselves.
        pub fn tracks(&self) -> &[Track] {
            self.tracks.as_ref()
        }

        /// Returns the tempo of the pattern in beats per minute.
        pub fn tempo(&self) -> f32 {
            self.tempo
        }
    }
}

protobuf_struct! {
    /// A single track that is a variation from one of the track slots in a project.
    ///
    /// Refer to the module-level documentation for more information on how
    /// the "track" concept participates in the Play/Play+ music data model.
    pub struct Track {
        #[1] steps: Repeated<Step>,
        #[2] length: u8,
        //#[3] tbd: u32, // TODO: Seems to always be 4 in every file I've tested. What is this? Steps per beat, or bit 3 of a bitmask?
        #[4] play_speed_numerator: u8,
        #[5] play_speed_denominator: u8,
        #[6] variation_index: u8,
        #[7] swing: u8,
        #[8] play_mode: u32,
        #[9] variations_mask: TrackVariationsMask
    }
    impl {
        /// Opens the file at the given path and attempts to interpret its
        /// content as a standalone track, using [`Self::from_bytes`].
        ///
        /// If you are using [`crate::Project`] then you may prefer to use
        /// [`crate::Project::read_variation_track`] instead.
        pub fn read_file(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
            let buf = std::fs::read(path)?;
            Self::from_bytes(buf)
        }

        /// Attempts to interpret the given bytes as the content of a standalone
        /// track file.
        pub fn from_bytes(bytes: impl AsRef<[u8]>) -> Result<Self, std::io::Error> {
            let mut ret = Self::default();
            ret.update_from_protobuf(FieldValue::Len(bytes.as_ref()))?;
            Ok(ret)
        }

        /// Returns the playback speed for the track as the numerator and denominator
        /// (respectively) of the selected fraction of the project-wide tempo.
        ///
        /// For example, if "2/3" is selected in "Track Speed", this returns `(2, 3)`.
        pub fn play_speed(&self) -> (u8, u8) {
            (self.play_speed_numerator, self.play_speed_denominator)
        }

        /// Returns all of the steps from the track that are within the current
        /// track length.
        ///
        /// If you shorten a track after already having placed notes in later
        /// steps then those are still stored in the track but are not played
        /// back and are not included in the result of this function. You can
        /// use [`Self::extraneous_steps`] to access any additional steps
        /// beyond the current track length.
        pub fn steps(&self) -> &[Step] {
            let count = core::cmp::min(self.length as usize, self.steps.len());
            &self.steps.as_ref()[..count]
        }

        /// Returns an iterator over only the steps that are marked as "active",
        /// meaning that they can cause music events to occur.
        ///
        /// Each result includes the index of the step, since filtering out
        /// inactive steps makes the resulting steps non-contiguous. The results
        /// are ordered by step index.
        pub fn active_steps(&self) -> impl Iterator<Item = (u8, &Step)> {
            self.steps().iter().enumerate().filter(|(_, step)| step.active()).map(|(idx, step)| (idx as u8, step))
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

        /// Returns which variation is selected for this track slot.
        ///
        /// This is only meaningful when the [`Track`] came directly from a
        /// [`Pattern`], in which case the object is describing whichever
        /// variation was active when the project was saved.
        ///
        /// A [`Track`] loaded directly from a track variation file (with the
        /// `.track` suffix) may or may not reflect the correct variation index,
        /// because in that case it's the filename that's authoritative for the
        /// variation index.
        pub fn variation_index(&self) -> u8 {
            self.variation_index
        }

        /// Returns the swing value for this track, as a percentage.
        ///
        /// 50% is the neutral value which effectively disables swing. Lower
        /// values cause notes to play early, and higher values cause notes
        /// to play late. The range of valid values is 25% to 75%.
        pub fn swing(&self) -> u8 {
            self.swing
        }

        /// Returns the play mode for this track, which decides which order
        /// the steps are to be visited in during playback.
        pub fn play_mode(&self) -> TrackPlayMode {
            self.play_mode.into()
        }

        /// Returns the raw integer equivalent of [`Self::play_mode`].
        pub fn play_mode_raw(&self) -> u32 {
            self.play_mode
        }

        /// Returns a mask of which variation indices are defined for this
        /// track. Variation indices correspond to the 16 columns of the
        /// track when the "Variation" mode is selected for it.
        ///
        /// This is only meaningful when the [`Track`] came directly from a
        /// [`Pattern`], describing which other variations are selectable.
        /// Each variation is stored in its own file, which you can load using
        /// [`super::Project::read_variation_track`] or [`Track::read_file`].
        pub fn variations_available(&self) -> TrackVariationsMask {
            self.variations_mask
        }
    }
}

protobuf_struct! {
    /// A single playback step inside a [`Track`].
    ///
    /// Refer to the module-level documentation for more information on how
    /// the "step" concept participates in the Play/Play+ music data model.
    ///
    /// Use either [`Self::sample_params`] or [`Self::midi_params`] to access
    /// the parameters for the step, depending on whether this step belongs
    /// to an audio (sample) track or to a MIDI/synth track.
    pub struct Step {
        #[1] params: StepParams,
        #[2] active: bool,
        #[3] params_mask: u32
    }
    impl {
        /// Indicates whether this step is active or not.
        ///
        /// Inactive steps are completely skipped during playback, and so their
        /// parameters are irrelevant and meaningless.
        pub fn active(&self) -> bool {
            self.active
        }

        /// Returns the value for the note parameter on this step, if any.
        pub fn note(&self) -> Option<u8> {
            // The note representation is the same for both track types,
            // so we'll just use the sample version of it here.
            self.sample_params().note()
        }

        /// Returns the value for the micromove parameter on this step, if any.
        pub fn micro_move(&self) -> Option<i16> {
            // The micromove representation is the same for both track types,
            // so we'll just use the sample version of it here.
            self.sample_params().micro_move()
        }

        /// Returns the values for the chance parameters on this step, if any.
        pub fn chance(&self) -> (Option<ChanceType>, Option<ChanceAction>) {
            // The chance representation is the same for both track types,
            // so we'll just use the sample version of it here.
            (self.sample_params().chance_type().map(|a| a.as_chance_type()), self.sample_params().chance_action())
        }

        /// Returns the repeat grid selected for this step, if any.
        ///
        /// Note that this is only meaningful if the repeat type is set to
        /// something other than "off".
        pub fn repeat_grid(&self) -> Option<RepeatGrid> {
            // The chance representation is the same for both track types,
            // so we'll just use the sample version of it here.
            self.sample_params().repeat_grid()
        }

        /// Returns the parameters of this step interpreted as it would be in
        /// an audio (sample) track, i.e. track indicies 0-7.
        pub fn sample_params(&self) -> SampleStepParams<'_> {
            SampleStepParams { params: &self.params, mask: self.params_mask }
        }

        /// Returns the parameters of this step interpreted as it would be in
        /// a MIDI/synth track, i.e. track indicies 8-15.
        pub fn midi_params(&self) -> MidiStepParams<'_> {
            MidiStepParams { params: &self.params, mask: self.params_mask }
        }
    }
}

/// Indicates which of the 16 possible variation indices available in a track
/// slot actually have a variation track associated with them.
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

    /// Returns an iterator over the variation indices that are marked as
    /// being present.
    ///
    /// It should then be possible to load the [`Track`] for each of the
    /// variations from its own file using
    /// [`super::Project::read_variation_track`] or [`Track::read_file`].
    /// However, it is probably better to rely directly on what files are
    /// present in the project directory, instead of trusting this secondary
    /// copy of that information.
    pub fn indices(self) -> impl Iterator<Item = u8> {
        let v = self.0;
        (0_u8..16_u8).filter(move |idx| {
            let mask = 1_u16 << idx;
            (v & mask) != 0
        })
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
    fn from_raw_step_param(raw: u16) -> Option<Self>
    where
        Self: Sized;
}

macro_rules! step_params_struct {
    {
        $( #[$attr:meta] )*
        $vis:vis struct $name:ident {
            $(
                $(#[doc = $fdoc:literal])*
                #[$fnum:literal] $fname:ident : $fty:ty
            ),*
        }
    } => {
        $( #[$attr] )*
        #[derive(Debug, Clone)]
        $vis struct $name<'a> {
            params: &'a StepParams,
            mask: u32,
        }
        impl<'a> $name<'a> {
            $(
                $(#[doc = $fdoc])*
                pub fn $fname(&self) -> Option<$fty> {
                    let mask = 1_u32 << $fnum;
                    if (self.mask & mask) == 0 {
                        return None;
                    }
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
        /// The sample volume adjustment.
        #[0] volume: SampleVolume,
        /// The position of the sample in the stereo field.
        ///
        /// Zero is center, -100 is full left, and +100 is full right.
        #[1] panning: i16,
        /// Selects either lowpass filter, highpass filter, or no filter, and
        /// when activated selects the cutoff frequency.
        ///
        /// Negative values select lowpass filter, positive values highpass
        /// filter, and zero disables the filter.
        #[2] filter_cutoff: i16,
        /// Selects the resonance applied by the filter at the frequency
        /// selected in [`Self::filter_cutoff`], as a percentage.
        #[3] filter_resonance: u16,
        /// Selects the bit depth reduction setting.
        ///
        /// (The encoding of this field is not clear to the author yet and
        /// may change in future releases.)
        #[4] bit_depth: u8,
        /// Selects the overdrive percentage.
        #[5] overdrive: u16,
        /// Selects the note to play, as a MIDI note where 60 represents C3.
        #[6] note: u8,
        /// Selects the amount of the signal to send to the main delay effect,
        /// as a percentage.
        #[7] delay_send: u16,
        /// Selects the amount of the signal to send to the main reverb effect,
        /// as a percentage.
        #[8] reverb_send: u16,
        /// Selects the sample to be played by its index into the project's
        /// sample bank.
        #[9] sample_idx: u16,
        /// Selects the start position within the sample.
        #[10] sample_start: u16,
        /// Selects the end position within the sample.
        #[11] sample_end: u16,
        /// Selects a micro pitch adjustment in cents, from -100 to 100 cents.
        #[12] micro_tune: i16,
        /// Configures a "fade in" time at the start of sample playback, as
        /// a percentage of the total length of the sample.
        #[13] sample_attack: u16,
        /// Configures a "fade out" time at the end of sample playback, as
        /// a percentage of the total length of the sample.
        #[14] sample_decay: u16,
        /// Specifies the index of the folder that the sample was selected from.
        ///
        /// This doesn't appear to actually affect playback, but it does affect
        /// which samples are available for selection on the "Sample" knob when
        /// editing the step.
        #[15] sample_folder_idx: u16,
        /// Selects the type of repeat ratcheting to use for this step.
        #[16] repeat_type: SampleRepeatType,
        /// Selects the step repetition density for the "repeat" feature.
        #[17] repeat_grid: RepeatGrid,
        /// Selects the "chance" mode used for this step. This allows various
        /// aspects of the step's behavior to be adjusted between repeated
        /// visits to the same step during playback.
        #[18] chance_type: ChanceTypeSelection,
        /// Selects the action that should occur when the configured chance mode
        /// is active for the step.
        #[19] chance_action: ChanceAction,
        /// Selects the "micro move" time for this step.
        #[20] micro_move: i16
        //#[21] tbd: i16 // TODO: What does this field represent? Most examples I've seen contain the value 109.
    }
}

step_params_struct! {
    /// The parameters for a [`Step`] interpreted as appropriate for a MIDI/synth
    /// track, i.e. track indices 8 through 15.
    pub struct MidiStepParams {
        /// Selects the MIDI velocity value to use for this step.
        #[0] velocity: u8,
        /// Selects the time between the "note on" and "note off" MIDI messages
        /// caused by this step.
        #[1] note_length: NoteLength,
        /// Selects the value for whichever CC is associated with the
        /// "Filter Cutoff" knob on this channel (defaulting to CC#74).
        #[2] cc_filter_cutoff: u8,
        /// Selects the value for whichever CC is associated with the
        /// "Filter Resonance" knob on this channel (defaulting to CC#71).
        #[3] cc_filter_resonance: u8,
        /// Selects the value for whichever CC is associated with the
        /// "Bit Depth" knob on this channel (defaulting to CC#13).
        #[4] cc_bit_depth: u8,
        /// Selects the value for whichever CC is associated with the
        /// "Overdrive" knob on this channel (defaulting to CC#12).
        #[5] cc_overdrive: u8,
        /// Selects the note to play, as a MIDI note where 60 represents C3.
        ///
        /// 12 is the lowest selectable note that actually plays. Zero represents
        /// the "No note" setting, for steps that only cause other effects such
        /// as CC or program changes.
        #[6] note: u8,
        /// Selects the value for whichever CC is associated with the
        /// "Delay Send" knob on this channel (defaulting to CC#19).
        #[7] cc_delay_send: u8,
        /// Selects the value for whichever CC is associated with the
        /// "Reverb Send" knob on this channel (defaulting to CC#17).
        #[8] cc_reverb_send: u8,
        /// Selects the MIDI channel to use for the MIDI messages caused by this
        /// step.
        ///
        /// This also represents which "device" the note is played out on: the
        /// main MIDI Jack, the USB MIDI interface, or a synth slot.
        #[9] channel: MidiChannel,
        /// Selects a chord type to play, which means that the step can
        /// potentially generate multiple "note on" and "note off" events
        /// at once to play all of the notes of a chord defined by the chord
        /// type and the node.
        #[10] chord: MidiChordType,
        // 11 intentionally skipped because it doesn't seem to be used?
        #[12] pitch_bend: i16,
        /// Selects the value for whichever CC is associated with the
        /// "Sample Attack" knob on this channel (defaulting to CC#22).
        #[13] cc_sample_attack: u8,
        /// Selects the value for whichever CC is associated with the
        /// "Sample Decay" knob on this channel (defaulting to CC#75).
        #[14] cc_sample_decay: u8,
        /// Selects a value to use in a "program change" message caused by
        /// this step, or a synth patch to select.
        #[15] program: u8,
        /// Selects the type of repeat ratcheting to use for this step.
        #[16] repeat_type: MidiRepeatType,
        /// Selects the step repetition density for the "repeat" feature.
        #[17] repeat_grid: RepeatGrid,
        /// Selects the "chance" mode used for this step. This allows various
        /// aspects of the step's behavior to be adjusted between repeated
        /// visits to the same step during playback.
        #[18] chance_type: ChanceTypeSelection,
        /// Selects the action that should occur when the configured chance mode
        /// is active for the step.
        #[19] chance_action: ChanceAction,
        /// Selects the "micro move" time for this step, in twelfths of a half step from -11 to +11.
        #[20] micro_move: i16
        //#[21] tbd: i16 // TODO: What does this field represent? Most examples I've seen contain the value 109.
    }
}

impl FromRawStepParam for u16 {
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        Some(raw)
    }
}

impl FromRawStepParam for i16 {
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        Some(raw as i16)
    }
}

impl FromRawStepParam for u8 {
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        Some(raw as u8)
    }
}

/// The type of effect selected for the "repeat" feature on a [`Step`] from
/// a sample (audio) track.
///
/// Refer to the Play/Play+ manuals (or experiment on your device) to learn
/// what each of these repeat types does.
#[repr(u8)]
#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SampleRepeatType {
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

impl FromRawStepParam for SampleRepeatType {
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        if raw > 17 {
            return None;
        }
        // Safety: We checked for valid range above
        Some(unsafe { core::mem::transmute(raw as u8) })
    }
}

impl TryFrom<SampleRepeatType> for MidiRepeatType {
    type Error = ();

    fn try_from(value: SampleRepeatType) -> Result<Self, Self::Error> {
        Ok(match value {
            SampleRepeatType::Off => MidiRepeatType::Off,
            SampleRepeatType::Straight => MidiRepeatType::Straight,
            SampleRepeatType::Fade => MidiRepeatType::Fade,
            SampleRepeatType::Raise => MidiRepeatType::Raise,
            SampleRepeatType::Pong => return Err(()),
            SampleRepeatType::ArpDown => return Err(()),
            SampleRepeatType::ArpUp => return Err(()),
            SampleRepeatType::Tank => MidiRepeatType::Tank,
            SampleRepeatType::Alien => MidiRepeatType::Alien,
            SampleRepeatType::Echo => return Err(()),
            SampleRepeatType::YourCrush => return Err(()),
            SampleRepeatType::Glitter => return Err(()),
            SampleRepeatType::Effectron => return Err(()),
            SampleRepeatType::ToAndFrom => return Err(()),
            SampleRepeatType::RoundTrip => return Err(()),
            SampleRepeatType::Octaves => return Err(()),
            SampleRepeatType::GameOver => return Err(()),
            SampleRepeatType::DownAndUp => return Err(()),
        })
    }
}

/// The type of effect selected for the "repeat" feature on a [`Step`] from
/// a MIDI/synth track.
///
/// Refer to the Play/Play+ manuals (or experiment on your device) to learn
/// what each of these repeat types does.
#[repr(u8)]
#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MidiRepeatType {
    Off = 0,
    Straight = 1,
    Fade = 2,
    Raise = 3,
    Broken = 4,
    Fixed = 5,
    Tank = 6,
    Alien = 7,
}

impl FromRawStepParam for MidiRepeatType {
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        if raw > 7 {
            return None;
        }
        // Safety: We checked for valid range above
        Some(unsafe { core::mem::transmute(raw as u8) })
    }
}

impl TryFrom<MidiRepeatType> for SampleRepeatType {
    type Error = ();

    fn try_from(value: MidiRepeatType) -> Result<Self, Self::Error> {
        Ok(match value {
            MidiRepeatType::Off => SampleRepeatType::Off,
            MidiRepeatType::Straight => SampleRepeatType::Straight,
            MidiRepeatType::Fade => SampleRepeatType::Fade,
            MidiRepeatType::Raise => SampleRepeatType::Raise,
            MidiRepeatType::Broken => return Err(()),
            MidiRepeatType::Fixed => return Err(()),
            MidiRepeatType::Tank => SampleRepeatType::Tank,
            MidiRepeatType::Alien => SampleRepeatType::Alien,
        })
    }
}

/// The step repetition density for the "repeat" feature on a [`Step`].
///
/// This is used along with [`SampleRepeatType`] and [`MidiRepeatType`] to
/// define the repeat behavior.
#[repr(u8)]
#[non_exhaustive]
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

impl RepeatGrid {
    /// Describes the grid as a number of hits over a number of steps, respectively.
    pub fn as_hits_steps(self) -> (u8, u8) {
        match self {
            RepeatGrid::TwoHitOneStep => (2, 1),
            RepeatGrid::ThreeHitOneStep => (3, 1),
            RepeatGrid::FourHitOneStep => (4, 1),
            RepeatGrid::EightHitOneStep => (8, 1),
            RepeatGrid::ThreeHitFourStep => (3, 4),
            RepeatGrid::FourHitFourStep => (4, 4),
            RepeatGrid::SixHitFourStep => (6, 4),
            RepeatGrid::EightHitFourStep => (8, 4),
            RepeatGrid::SixteenHitFourStep => (16, 4),
            RepeatGrid::TwoHitEightStep => (2, 8),
            RepeatGrid::ThreeHitEightStep => (3, 8),
            RepeatGrid::FourHitEightStep => (4, 8),
            RepeatGrid::SixHitHeightStep => (6, 8),
            RepeatGrid::EightHitEightStep => (8, 8),
            RepeatGrid::SixteenHitEightStep => (16, 8),
            RepeatGrid::ThirtyTwoHitEightStep => (32, 8),
        }
    }
}

impl FromRawStepParam for RepeatGrid {
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        if raw > 15 {
            return None;
        }
        // Safety: We checked for valid range above
        Some(unsafe { core::mem::transmute(raw as u8) })
    }
}

/// A direct representation of the Chance types selectable using the Chance
/// encoder on the Polyend Play/Play+.
///
/// [`ChanceType`] provides a possibly-more-helpful representation of chance
/// type which you can convert to using [`ChanceTypeSelection::as_chance_type`].
#[repr(u8)]
#[non_exhaustive]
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
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        if raw > 42 {
            return None;
        }
        // Safety: We checked for valid range above
        Some(unsafe { core::mem::transmute(raw as u8) })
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
    /// Matches every time the step is visited.
    Always,
    /// Matches on the specified percentage of visits to the step.
    Percent(u8),
    /// Matches if the previous step that used chance had matched.
    GroupWithLast,
    /// Matches for the number of visits specified in `play`, and then does not
    /// match for the number of visits specified in `skip`, and then repeats
    /// that sequence.
    PlaySkip { play: u8, skip: u8 },
    /// Does not match for the number of visits specified in `skip`, and then
    /// matches for the number of visits specified in `play`, and then repeats
    /// that sequence.
    SkipPlay { skip: u8, play: u8 },
}

impl ChanceType {
    /// Returns the number of visits of an associated step that would be
    /// required to cover all of the outcomes of this chance type, or `None`
    /// if that's impossible to determine.
    ///
    /// "Impossible to determine" means that it's either [`Self::Percent`] or
    /// [`Self::GroupWithLast`], because both of those rely on state from
    /// outside of the chance type.
    ///
    /// Note that in play modes where the step is visited more than once, or
    /// not visited at all, the result of this is harder to make use of. It's
    /// also tricky if different steps in a track have different numbers of
    /// required visits that don't have a common factor that's in range.
    pub fn visits_required(self) -> Option<u16> {
        match self {
            ChanceType::Always => Some(1),
            ChanceType::Percent(_) => None,
            ChanceType::GroupWithLast => None,
            ChanceType::PlaySkip { play, skip } => Some(play as u16 + skip as u16),
            ChanceType::SkipPlay { skip, play } => Some(skip as u16 + play as u16),
        }
    }
}

/// Specifies which action should be performed for a [`Step`] based on its
/// [`ChanceType`].
///
/// The selected action occurs when the chance type matches. For example,
/// selecting [`ChanceAction::PlayStep`] along with one of the
/// [`ChanceType::Percent`] options means that the step will cause events
/// only the specified percentage of the time.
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
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        if raw > 9 {
            return None;
        }
        // Safety: We checked for valid range above
        Some(unsafe { core::mem::transmute(raw as u8) })
    }
}

/// Specifies what chord to play, if any, for a [`Step`] in a MIDI/Synth track.
///
/// When any variant other than [`MidiChordType::None`] is selected, the step
/// causes multiple "note on" events at once for all notes in the chord defined
/// by the step's note and the selected chord type.
#[repr(u8)]
#[non_exhaustive]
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
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        if raw > 20 {
            return None;
        }
        // Safety: We checked for valid range above
        Some(unsafe { core::mem::transmute(raw as u8) })
    }
}

#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MidiChannel {
    /// A MIDI channel on the TRS MIDI Jack.
    Jack(u8),
    /// A MIDI channel on the USB MIDI interface.
    Usb(u8),
    /// One of the integrated synth slots.
    ///
    /// This is zero-indexed, so slot numbers 0-2 correspond to
    /// what the Play+ menus refer to as synths 1-3.
    Synth(u8),
}

impl MidiChannel {
    /// Returns the index into the slice returned by
    /// [`crate::settings::Settings::midi_cc_mappings`] which contains the
    /// mappings for this channel, if any.
    ///
    /// In particular, synth channels do not have CC mappings (they use patch
    /// macros instead) and so this returns `None` for those.
    pub fn project_cc_mappings_index(self) -> Option<usize> {
        match self {
            MidiChannel::Jack(ch) => Some(ch as usize),
            MidiChannel::Usb(ch) => Some((ch + 16) as usize),
            MidiChannel::Synth(_) => None,
        }
    }
}

impl FromRawStepParam for MidiChannel {
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        let channel_num = (raw & 0xf) as u8;
        let type_num = (raw >> 4) & 0x3;
        match type_num {
            0 => Some(Self::Jack(channel_num)),
            1 => Some(Self::Usb(channel_num)),
            2 => {
                if channel_num < 4 {
                    Some(Self::Synth(channel_num))
                } else {
                    // A future model could use these remaining unused values
                    // for anything, so we'll mask them out for now to avoid
                    // causing confusion if this is used with a version that
                    // didn't eist when it was written.
                    None
                }
            }
            _ => None,
        }
    }
}

/// Defines what order the steps of a track are visited in.
///
/// Refer to the Play/Play+ manual (or experiment on your device) to learn
/// exactly what each of these play modes does. During playback you can observe
/// the order by watching the steps being highlighted on the grid.
#[repr(u8)]
#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum TrackPlayMode {
    Forward = 0,
    Reverse = 1,
    FirstSteps = 2,
    GoGo = 3,
    TwoStepper = 4,
    Thumper = 5,
    Doublestep = 6,
    Euphoria = 7,
    Tristram = 8,
    Funkster = 9,
    Trigger = 10,
    Hattrick = 11,
    Averidger = 12,
    Reorganizer = 13,
    Mashup = 14,
    Mirror = 15,
    Clublab = 16,
    Clubdub = 17,
    Repeater = 18,
    TheEnd = 19,
    Tripler = 20,
    Breaker = 21,
    Stomper = 22,
    Tetris = 23,
    Recognizer = 24,
    Varibeat = 25,
    Complicator = 26,
    NinthGrade = 27,
    Irregulario = 28,
    Stepper = 29,
    Revizor = 30,
    Baker = 31,
    Lab = 32,
    Dub = 33,
    Pixelizer = 34,
}

impl From<u32> for TrackPlayMode {
    fn from(value: u32) -> Self {
        if value > 34 {
            return TrackPlayMode::Forward;
        }
        // Safety: We checked for valid range above
        unsafe { core::mem::transmute(value as u8) }
    }
}

/// Represents the volume for a sample step directly as the Play/Play+
/// file format represents it.
///
/// Specifically, it's stored as an integer where each whole decibel
/// increments by 200 and 7600 represents 0 dB. Only whole decibels are
/// selectable using the volume knob, but this representation can
/// actually preserve differences as small as 0.005 dB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SampleVolume(u16);

impl SampleVolume {
    /// Wrap the given raw value in a [`SampleVolume`], directly.
    pub fn from_raw(raw: u16) -> Self {
        Self(raw)
    }

    /// Convert the given number of relative decibels into a [`SampleVolume`],
    /// if possible.
    ///
    /// Positive infinity and NaN, and values outside of the representable
    /// range, return `None`. Other values are rounded to the nearest
    /// 0.005 dB increment as part of the conversion.
    pub fn from_decibels(db: f32) -> Option<Self> {
        if db.is_infinite() {
            if db.is_sign_negative() {
                return Some(Self(0));
            } else {
                return None;
            }
        }
        if db.is_nan() {
            return None;
        }
        let tmp = ((db * 200.0) + 7600.0).round_ties_even();
        if tmp <= u16::MAX as f32 {
            Some(Self(tmp as u16))
        } else {
            None
        }
    }

    /// Unwrap the raw representation as a `u16`.
    pub fn as_raw(self) -> u16 {
        self.0
    }

    /// Convert the volume to a relative decibel value, or to negative infinity.
    pub fn as_decibels(self) -> f32 {
        if self.0 == 0 {
            return f32::NEG_INFINITY;
        }
        let tmp = self.0 as i32 - 7600;
        (tmp as f32) / 200.0
    }
}

impl FromRawStepParam for SampleVolume {
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        Some(Self(raw))
    }
}

/// The length of a MIDI note, stored internally in the same way the Play/Play+
/// file format stores it, where 60 means one step and other values are
/// fractions or multiples of that reference value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteLength(u16);

impl NoteLength {
    /// The [`NoteLength`] value that represents one step.
    pub const ONE_STEP: Self = Self(60);

    /// The note length expressed as a number of 60ths of a step.
    ///
    /// This is the device's native encoding of note length.
    pub fn as_60th_steps(self) -> u16 {
        self.0
    }

    /// The note length expressed as an f32 coefficient of one step.
    pub fn as_f32(self) -> f32 {
        self.0 as f32 / Self::ONE_STEP.0 as f32
    }

    /// The note length expressed as a number of quarter steps.
    ///
    /// This assumes that the value is one of the increments selectable from
    /// the knob on a Play/Play+ which moves in increments of 0.25. If a
    /// future product with a backward-compatible project format ends up using
    /// this field in a way where that doesn't hold anymore then this would
    /// produce inaccurate results, but it should be correct for practical
    /// purposes as of Play firmware 1.6.0 and Play+ firmware 1.3.0.
    pub fn as_quarter_steps(self) -> u8 {
        // We're assuming increments of one quarter here and therefore that
        // the denominator would be 4 (before reducing) which is why this
        // would produce incorrect results for values beyond what current
        // firmware uses: the following would introduce rounding inaccuracy.
        (self.0 / 15) as u8
    }
}

impl FromRawStepParam for NoteLength {
    fn from_raw_step_param(raw: u16) -> Option<Self> {
        Some(Self(raw))
    }
}
