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

        // TODO: Figure out the layout of StepParams, which seems to just be
        // an array of u16 values where each one corresponds to one of the
        // step parameters, but it'll take some fiddling to learn which is which.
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
