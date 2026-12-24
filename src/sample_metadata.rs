//! Representation of a project's sample metadata.
//!
//! The actual samples are just loose `.wav` files in the `samples` subdirectory
//! whose names each start with three decimal digits representing the sample
//! index.
//!
//! But there's also a `samplesMetadata` file in that directory which describes
//! some additional metadata for each of the configured samples, and the
//! "folders" they were assigned to in the sample pack(s) they were loaded from.
//!
//! [`SamplesMetadata`] represents the content of a `samplesMetadata` file.

use protobuf_core::FieldValue;

use crate::proto::{Repeated, UpdateFromProtobuf, protobuf_struct};

protobuf_struct! {
    /// Metadata for all of the samples in a project.
    ///
    /// Refer to the module-level documentation for more on how samples are
    /// laid out in a project.
    pub struct SamplesMetadata {
        #[1] samples: Repeated<SampleMetadata>,
        #[2] folder_count: u32,
        #[3] folder_names: Repeated<String>
    }
    impl {
        /// Opens the file at the given path and attempts to interpret its
        /// content as samples metadata, using [`Self::from_bytes`].
        ///
        /// If you are using [`crate::Project`] then you may prefer to use
        /// [`crate::Project::read_samples_metadata`] instead.
        pub fn read_file(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
            let buf = std::fs::read(path)?;
            Self::from_bytes(buf)
        }

        /// Attempts to interpret the given bytes as the content of a samples
        /// metadata file.
        pub fn from_bytes(bytes: impl AsRef<[u8]>) -> Result<Self, std::io::Error> {
            let mut ret = Self::default();
            ret.update_from_protobuf(FieldValue::Len(bytes.as_ref()))?;
            Ok(ret)
        }

        /// Returns the metadata for all of the samples in the project.
        pub fn samples(&self) -> &[SampleMetadata] {
            self.samples.as_ref()
        }

        /// Returns the names of each "folder" that a sample may belong to.
        ///
        /// The indices of the result correspond to the result of
        /// [`SampleMetadata::folder_index`] in the results of
        /// [`Self::samples`].
        pub fn folder_names(&self) -> &[String] {
            let count = core::cmp::min(self.folder_count as usize, self.folder_names.len());
            &self.folder_names.as_ref()[..count]
        }
    }
}

protobuf_struct! {
    /// The metadata for a single sample from a [`SamplesMetadata`].
    pub struct SampleMetadata {
        #[1] folder_index: u32
    }
    impl {
        /// Returns the index into the result of
        /// [`SamplesMetadata::folder_names`] on the same metadata where
        /// this object came from giving the name of the folder this sample
        /// was loaded from.
        pub fn folder_index(&self) -> usize {
            self.folder_index as usize
        }
    }
}
