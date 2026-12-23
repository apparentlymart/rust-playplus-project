use protobuf_core::FieldValue;

use crate::proto::{UpdateFromProtobuf, protobuf_struct};

protobuf_struct! {
    pub struct Settings {
        #[2] project_name: String,
        #[12] project_dir: String,
        #[13] scale_type: u32,
        #[14] scale_root: u32,
        #[16] tempo: f32,
        #[18] master_volume_db: i32,
        #[20] scale_filter: bool
        // TODO: #[24] midi_cc_mappings: Repeated<MidiCcMapping>,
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
        pub fn tempo(&self) -> f32 {
            self.tempo
        }
    }
}
