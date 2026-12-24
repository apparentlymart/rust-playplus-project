#![feature(dirfd)]

use std::{fs::Dir, io::Read};

pub(crate) mod proto;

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
