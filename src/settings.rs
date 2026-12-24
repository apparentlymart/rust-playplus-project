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
        #[24] midi_cc_mappings: Repeated<MidiCcMapping>,
        // TODO: Repeated<T> doesn't currently support types whose encoding
        // is "packed", meaning that it appears as just a single "Len" field
        // with all of the encoded values concatenated together in it. Not
        // sure yet how best to handle that since it requires handling "Len"
        // differently depending on whether T is a type eligible for packing
        // or not, and we're already relying on its handling of ineligible
        // tupes for midi_cc_mappings and synth_slots. Maybe it's best to
        // just add a separate RepeatedMaybePacked type for that?
        //#[26] reverb_params: Repeated<i32>,
        //#[27] delay_params: Repeated<i32>,
        //#[26] something_params: Repeated<i32>,
        //#[29] limiter_params: Repeated<i32>,
        #[31] synth_slots: Repeated<SynthSlot>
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

protobuf_struct! {
    pub struct SynthSlot {
        #[1] gain_db: f32,
        #[2] polyphony: u8,
        #[3] engine_id: i32,
        #[4] panning: f32,
        #[5] preset_name: String
    }
    impl {
        pub fn preset_name(&self) -> &str {
            &self.preset_name
        }

        pub fn engine_id_raw(&self) -> i32 {
            self.engine_id
        }

        pub fn polyphony(&self) -> u8 {
            self.polyphony
        }

        pub fn gain_db(&self) -> f32 {
            self.gain_db
        }

        pub fn panning(&self) -> f32 {
            self.panning
        }
    }
}
