use std::borrow::Cow;

#[derive(Debug, Clone)]
pub struct Settings<'a> {
    buf: Cow<'a, [u8]>,
}

impl<'a> Settings<'a> {
    pub fn open_file(path: impl AsRef<std::path::Path>) -> Result<Self, std::io::Error> {
        let buf = std::fs::read(path)?;
        Ok(Self::for_bytes_owned(buf))
    }

    pub(crate) fn for_bytes(bytes: &'a [u8]) -> Self {
        Self {
            buf: Cow::Borrowed(bytes),
        }
    }

    pub(crate) fn for_bytes_owned(bytes: Vec<u8>) -> Self {
        Self {
            buf: Cow::Owned(bytes),
        }
    }

    pub fn iter_raw(&'a self) -> impl Iterator<Item = std::io::Result<RawSetting<'a>>> {
        RawSettingIter { buf: &self.buf }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RawSetting<'a> {
    pub code: u8,
    pub body: &'a [u8],
}

struct RawSettingIter<'a> {
    buf: &'a [u8],
}

impl<'a> Iterator for RawSettingIter<'a> {
    type Item = std::io::Result<RawSetting<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.buf.is_empty() {
            return None;
        }
        let code = self.buf[0];
        let body_len: usize = match code {
            0x12 | 0x62 | 0x2a => {
                // name, directory, and another string of unknown meaning but maybe a Synth preset name?
                if self.buf.len() < 2 {
                    return Some(Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "missing length for string setting",
                    )));
                }
                self.buf[1] as usize + 1
            }
            0x85 => 5, // includes the bpm as an f32, but also some other leading byte of unknown meaning
            0xc2 => 12, // MIDI CC mapping
            0x20 => 5, // unknown meaning
            0x90 => 11, // unknown meaning
            0x08 | 0x18 | 0x68 | 0x70 => 1, // unknown meaning
            0xa0 | 0xa8 | 0xb0 => 2, // unknown meaning
            0x25 => 4, // unknown meaning
            0xfa => 9, // unknown meaning
            0xc8 => 52, // probably not actually correct, but just skipping over some as-yet-unframed bytes
            _ => {
                return Some(Err(std::io::Error::other(format!(
                    "unsupported setting code 0x{code:02x}"
                ))));
            }
        };
        if (self.buf.len() - 1) < body_len {
            return Some(Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                format!("truncated setting of code 0x{code:02x}"),
            )));
        }
        let (current, remain) = self.buf.split_at(body_len + 1);
        let body = &current[1..];
        self.buf = remain;
        Some(Ok(RawSetting { code, body }))
    }
}
