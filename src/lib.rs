//! This is a library for reading the information from a project directory
//! created by a
//! [Polyend Play](https://polyend.com/play/) or
//! [Polyend Play+](https://polyend.com/play-plus/) "groovebox".
//!
//! <div class="warning">
//! <strong>This is not an official Polyend project:</strong>
//! This is a third-party parser created through reverse-engineering the files
//! created by a Polyend Play+ owned by the library's author. It's likely that
//! some or all of this implementation is incorrect compared to the primary
//! implementation in the firmware of these devices. This documentation uses the
//! "Polyend" trademark and product names only for descriptive purposes.
//! </div>
//!
//! This library focuses on exposing the raw data model encoded in the project
//! files with minimal additional abstraction. In particular, this does not
//! attempt to hide some interesting implementation details of the format,
//! though some of the apparent consequences of those details are described in
//! documentation.
//!
//! The Play/Play+ project files all appear to use the Protocol Buffers wire
//! format, and therefore this library approximately follows the usual
//! backward- and forward-compatibility behaviors associated with that format,
//! such as silently ignoring unrecognized fields and returning default values
//! for fields that are not explicitly represented. However, it was primarily
//! tested with files created using Polyend Play+ firmware v1.3.0, and so files
//! created with other versions may not produce equivalent results.
//!
//! # Features
//!
//! The main [`Project`] type is built around [`std::fs::Dir`], which is part
//! of the `dirfd` experimental feature at the time of publishing this version
//! of the library. It will therefore work only on a nightly build of Rust.
//!
//! To allow use of this library on stable Rust in the meantime there is a
//! feature named `project` which is on by default but can be deactivated in
//! your own `Cargo.toml` to exclude [`Project`] while retaining all of the
//! other functionality. You could then directly use functions like
//! [`patterns::Pattern::read_file`] to access the individual files using
//! paths you construct yourself.
#![cfg_attr(feature = "project", feature(dirfd))]

use std::{fs::Dir, io::Read};

pub(crate) mod proto;

pub mod patterns;
pub mod sample_metadata;
pub mod settings;
pub mod synths;

/// An open project, represented by a directory containing various metadata
/// files and samples.
#[cfg(feature = "project")]
pub struct Project {
    dir: Dir,
}

#[cfg(feature = "project")]
impl Project {
    /// Open a directory at the given path, interpreting it as a Play/Play+
    /// project directory.
    ///
    /// This function checks that the path refers to a directory that exists,
    /// but does not inspect the contents of the directory at all. If you pass
    /// a path to a directory that isn't a project then methods on the resulting
    /// object are likely to fail.
    pub fn open_dir(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
        let dir = Dir::open(path)?;
        Ok(Self { dir })
    }

    /// Reads the project-wide settings from the project.
    ///
    /// Refer to [`settings`] for more information on the project-wide settings.
    ///
    /// This opens and reads the file named `settings` in the root of the
    /// project directory.
    pub fn read_settings<'buf>(&self) -> Result<settings::Settings, std::io::Error> {
        let mut f = self.dir.open_file("settings")?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        settings::Settings::from_bytes(buf)
    }

    /// Reads the sample-related metadata information from the project.
    ///
    /// Refer to [`sample_metadata`] for more information on the sample metadata.
    ///
    /// This opens and reads the file named `samplesMetadata` from the `samples`
    /// subdirectory of the project.
    pub fn read_samples_metadata<'buf>(
        &self,
    ) -> Result<sample_metadata::SamplesMetadata, std::io::Error> {
        let mut f = self.dir.open_file("samples/samplesMetadata")?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        sample_metadata::SamplesMetadata::from_bytes(buf)
    }

    /// Reads pattern with the given index from the project.
    ///
    /// Refer to [`patterns`] for more information on how patterns and tracks
    /// are represented.
    ///
    /// This opens and reads a file named `patterns/{idx}.pattern`, substituting
    /// the decimal representation of the given index.
    ///
    /// Pattern indices correspond to the grid of cells on the Patterns page,
    /// where zero is the top left, one is the cell to the right of that one,
    /// and so on counting first along the first row, then the second row, etc.
    ///
    /// There are 128 pattern slots in total, numbered 0 through 127.
    ///
    /// Note that each pattern contains a set of 16 tracks -- 8 sample tracks
    /// and 8 Synth/MIDI tracks -- where each one is effectively a copy of
    /// whatever variation track was selected for that track index at the time
    /// the project was saved. To access other track variations you'll need to
    /// use [`Self::read_variation_track`], which directly reads the separate
    /// file for the requested track variation.
    pub fn read_pattern(&self, idx: u8) -> Result<patterns::Pattern, std::io::Error> {
        let filename = format!("patterns/{idx}.pattern");
        let mut f = self.dir.open_file(filename)?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        patterns::Pattern::from_bytes(buf)
    }

    /// Reads a variation track from the project.
    ///
    /// Refer to [`patterns`] for more information on how patterns, tracks,
    /// and variations are represented.
    ///
    /// This opens and reads a file named
    /// `patterns/{pattern_idx}-{track_idx}-{variation_idx}.track`, substituting
    /// the decimal representations of all of the given indices.
    pub fn read_variation_track(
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

    /// Reads the patch stored for one of the synth patch slots.
    pub fn read_synth_patch(&self, slot_idx: u8) -> Result<synths::SynthPatch, std::io::Error> {
        let filename = format!("{slot_idx}.patch");
        let mut f = self.dir.open_file(filename)?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        synths::SynthPatch::from_bytes(buf)
    }
}

#[cfg(test)]
mod tests;
