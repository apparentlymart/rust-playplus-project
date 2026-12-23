use protobuf_core::{AsRefExtProtobuf, FieldValue};

#[derive(Debug, Clone, Default)]
pub struct Settings {
    project_name: String,
}

impl Settings {
    pub fn open_file(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
        let buf = std::fs::read(path)?;
        Self::from_bytes(buf)
    }

    pub(crate) fn from_bytes(bytes: impl AsRef<[u8]>) -> Result<Self, std::io::Error> {
        let mut ret = Settings::default();
        for field in bytes.read_protobuf_fields() {
            match field {
                Ok(field) => match field.field_number.as_u32() {
                    2 => {
                        if let FieldValue::Len(b) = field.value {
                            ret.project_name = String::from_utf8_lossy(b).to_string();
                        }
                    }
                    _ => {
                        // We ignore field numbers that we don't recognize.
                    }
                },
                Err(err) => return Err(std::io::Error::other(err)),
            }
        }
        Ok(ret)
    }
}
