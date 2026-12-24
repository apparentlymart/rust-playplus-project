use protobuf_core::FieldValue;

use crate::proto::{Repeated, UpdateFromProtobuf, protobuf_struct};

protobuf_struct! {
    pub struct SamplesMetadata {
        #[1] samples: Repeated<SampleMetadata>,
        #[2] folder_count: u32,
        #[3] folder_names: Repeated<String>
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

        pub fn samples(&self) -> &[SampleMetadata] {
            self.samples.as_ref()
        }

        pub fn folder_names(&self) -> &[String] {
            let count = core::cmp::min(self.folder_count as usize, self.folder_names.len());
            &self.folder_names.as_ref()[..count]
        }
    }
}

protobuf_struct! {
    pub struct SampleMetadata {
        #[1] folder_index: u32
    }
    impl {
    }
}
