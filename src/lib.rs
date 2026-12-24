#![feature(dirfd)]

use std::{fs::Dir, io::Read};

pub(crate) mod proto;

pub mod patterns;
pub mod sample_metadata;
pub mod settings;

pub struct Project {
    dir: Dir,
}

impl Project {
    pub fn open_dir(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
        let dir = Dir::open(path)?;
        Ok(Self { dir })
    }

    pub fn open_settings<'buf>(&self) -> Result<settings::Settings, std::io::Error> {
        let mut f = self.dir.open_file("settings")?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        settings::Settings::from_bytes(buf)
    }

    pub fn open_samples_metadata<'buf>(
        &self,
    ) -> Result<sample_metadata::SamplesMetadata, std::io::Error> {
        let mut f = self.dir.open_file("samples/samplesMetadata")?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        sample_metadata::SamplesMetadata::from_bytes(buf)
    }

    /// Attempts to open the pattern of the given index from the project.
    ///
    /// Pattern indices correspond to the grid of cells on the Patterns page,
    /// where zero is the top left, one is the cell to the right of that one,
    /// and so on counting first along the first row, then the second row, etc.
    ///
    /// There are 128 pattern slots in total, numbered 0 through 127.
    ///
    /// Note that each pattern contains a set of 16 tracks -- 8 sample trakcs
    /// and 8 Synth/MIDI tracks -- where each one is effectively a copy of
    /// whatever variation was selected for that track at the time the project
    /// was saved. To access other variations of a track you'll need to use
    /// [`Self::open_track_variation`], which directly reads the separate file
    /// for the requested variation of the requested track in the requested
    /// pattern.
    pub fn open_pattern(&self, idx: u8) -> Result<patterns::Pattern, std::io::Error> {
        let filename = format!("patterns/{idx}.pattern");
        let mut f = self.dir.open_file(filename)?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        patterns::Pattern::from_bytes(buf)
    }

    pub fn open_track_variation(
        &self,
        pattern_idx: u8,
        track_idx: u8,
        variation_idx: u8,
    ) -> Result<patterns::Track, std::io::Error> {
        let filename = format!("patterns/{pattern_idx}-{track_idx}-{variation_idx}.track");
        let mut f = self.dir.open_file(filename)?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        patterns::Track::from_bytes(buf)
    }
}

#[cfg(test)]
mod tests;

proto::protobuf_struct! {
    pub struct Example {
        #[2] project_name: String,
        #[16] tempo: f32
    }
    impl {
        pub fn project_name(self) -> String {
            self.project_name
        }
    }
}
