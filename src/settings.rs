use protobuf_core::FieldValue;

use crate::proto::{Repeated, UpdateFromProtobuf, protobuf_struct};

protobuf_struct! {
    pub struct Settings {
        #[2] project_name: String,
        #[12] project_dir: String,
        #[13] scale_type: u32,
        #[14] scale_root: u32,
        #[16] tempo: f32,
        #[18] master_volume_db: i32,
        #[20] scale_filter: bool,
        #[24] midi_cc_mappings: Repeated<MidiCcMapping>
        // TODO: #[26] reverb_params: Repeated<i32>,
        // TODO: #[27] delay_params: Repeated<i32>,
        // TODO: #[26] something_params: Repeated<i32>,
        // TODO: #[29] limiter_params: Repeated<i32>,
        // TODO: #[24] synth_slots: Repeated<SynthSlot>,
    }
    impl {
        pub fn open_file(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
            let buf = std::fs::read(path)?;
            Self::from_bytes(buf)
        }

        pub(crate) fn from_bytes(bytes: impl AsRef<[u8]>) -> Result<Self, std::io::Error> {
            let mut ret = Self::default();
            ret.update_from_protobuf(FieldValue::Len(bytes.as_ref()))?;
            Ok(ret)
        }

        pub fn project_name(&self) -> &str {
            &self.project_name
        }

        pub fn project_dir(&self) -> &str {
            &self.project_dir
        }

        pub fn scale_type(&self) -> u32 {
            self.scale_type
        }

        pub fn scale_root(&self) -> u32 {
            self.scale_root
        }

        pub fn tempo(&self) -> f32 {
            self.tempo
        }

        pub fn master_volume_db(&self) -> i32 {
            self.master_volume_db
        }

        pub fn scale_filter(&self) -> bool {
            self.scale_filter
        }

        pub fn midi_cc_mappings(&self) -> &[MidiCcMapping] {
            self.midi_cc_mappings.as_ref()
        }
    }
}

protobuf_struct! {
    pub struct MidiCcMapping {
        #[1] bytes: MidiCcMappingBytes
    }
    impl {
        pub fn mapped_controls(&self) -> &[u8; 8] {
            &self.bytes.0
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
