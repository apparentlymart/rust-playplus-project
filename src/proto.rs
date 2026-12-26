use std::borrow::Borrow;

use protobuf_core::FieldValue;

pub(crate) trait UpdateFromProtobuf: Default {
    fn update_from_protobuf(&mut self, new_value: FieldValue<&[u8]>) -> Result<(), std::io::Error>;
}

impl<T: UpdateFromProtobuf> UpdateFromProtobuf for Option<T> {
    fn update_from_protobuf(&mut self, new_value: FieldValue<&[u8]>) -> Result<(), std::io::Error> {
        let mut new = T::default();
        <T as UpdateFromProtobuf>::update_from_protobuf(&mut new, new_value)?;
        *self = Some(new);
        Ok(())
    }
}

#[derive(Debug, Default, Clone)]
pub(crate) struct Repeated<T> {
    items: Vec<T>,
}

impl<T> Repeated<T> {
    pub fn len(&self) -> usize {
        self.items.len()
    }
}

impl<T: UpdateFromProtobuf + Default> UpdateFromProtobuf for Repeated<T> {
    fn update_from_protobuf(&mut self, new_value: FieldValue<&[u8]>) -> Result<(), std::io::Error> {
        let mut new = T::default();
        <T as UpdateFromProtobuf>::update_from_protobuf(&mut new, new_value)?;
        self.items.push(new);
        Ok(())
    }
}

impl<T> AsRef<[T]> for Repeated<T> {
    fn as_ref(&self) -> &[T] {
        &self.items
    }
}

impl<T> Borrow<[T]> for Repeated<T> {
    fn borrow(&self) -> &[T] {
        &self.items
    }
}

macro_rules! ufp_uint {
    ($t:ty) => {
        impl UpdateFromProtobuf for $t {
            fn update_from_protobuf(
                &mut self,
                new_value: FieldValue<&[u8]>,
            ) -> Result<(), std::io::Error> {
                Ok(match new_value {
                    FieldValue::Varint(varint) => {
                        let v = varint.to_uint64();
                        *self = v.try_into().map_err(|e| std::io::Error::other(e))?;
                    }
                    FieldValue::I32(raw) => {
                        let v = u32::from_le_bytes(raw);
                        *self = v.try_into().map_err(|e| std::io::Error::other(e))?;
                    }
                    FieldValue::I64(raw) => {
                        let v = u64::from_le_bytes(raw);
                        *self = v.try_into().map_err(|e| std::io::Error::other(e))?;
                    }
                    _ => return Err(std::io::Error::other("incorrect wire type")),
                })
            }
        }
    };
}

macro_rules! ufp_sint {
    ($t:ty) => {
        impl UpdateFromProtobuf for $t {
            fn update_from_protobuf(
                &mut self,
                new_value: FieldValue<&[u8]>,
            ) -> Result<(), std::io::Error> {
                Ok(match new_value {
                    FieldValue::Varint(varint) => {
                        let v = varint.to_int64();
                        *self = v.try_into().map_err(|e| std::io::Error::other(e))?;
                    }
                    FieldValue::I32(raw) => {
                        let v = i32::from_le_bytes(raw);
                        *self = v.try_into().map_err(|e| std::io::Error::other(e))?;
                    }
                    FieldValue::I64(raw) => {
                        let v = i64::from_le_bytes(raw);
                        *self = v.try_into().map_err(|e| std::io::Error::other(e))?;
                    }
                    _ => return Err(std::io::Error::other("incorrect wire type")),
                })
            }
        }
    };
}

ufp_uint!(u8);
ufp_sint!(i8);
ufp_uint!(u16);
ufp_sint!(i16);
ufp_uint!(u32);
ufp_sint!(i32);
ufp_uint!(u64);
ufp_sint!(i64);

impl UpdateFromProtobuf for bool {
    fn update_from_protobuf(&mut self, new_value: FieldValue<&[u8]>) -> Result<(), std::io::Error> {
        Ok(match new_value {
            FieldValue::Varint(varint) => {
                let v = varint.to_uint64();
                *self = v != 0;
            }
            FieldValue::I32(raw) => {
                let v = u32::from_le_bytes(raw);
                *self = v != 0;
            }
            FieldValue::I64(raw) => {
                let v = u64::from_le_bytes(raw);
                *self = v != 0;
            }
            _ => return Err(std::io::Error::other("incorrect wire type")),
        })
    }
}

impl UpdateFromProtobuf for f32 {
    fn update_from_protobuf(&mut self, new_value: FieldValue<&[u8]>) -> Result<(), std::io::Error> {
        Ok(match new_value {
            FieldValue::I32(raw) => {
                *self = f32::from_le_bytes(raw);
            }
            _ => return Err(std::io::Error::other("incorrect wire type")),
        })
    }
}

impl UpdateFromProtobuf for f64 {
    fn update_from_protobuf(&mut self, new_value: FieldValue<&[u8]>) -> Result<(), std::io::Error> {
        Ok(match new_value {
            FieldValue::I64(raw) => {
                *self = f64::from_le_bytes(raw);
            }
            _ => return Err(std::io::Error::other("incorrect wire type")),
        })
    }
}

impl UpdateFromProtobuf for String {
    fn update_from_protobuf(&mut self, new_value: FieldValue<&[u8]>) -> Result<(), std::io::Error> {
        let FieldValue::Len(raw) = new_value else {
            return Err(std::io::Error::other("incorrect wire type"));
        };
        *self = String::from_utf8_lossy(raw).to_string();
        Ok(())
    }
}

macro_rules! protobuf_struct {
    {
        $( #[$attr:meta] )*
        $v:vis struct $n:ident {
            $(
                #[$fnum:literal] $fname:ident : $fty:ty
            ),*
        }
        impl $impl:tt
     } => {
        $( #[$attr] )*
        #[derive(Debug, Default, Clone)]
        $v struct $n {
            $(
                $fname : $fty
            ),*
        }

        impl $n $impl

        impl $crate::proto::UpdateFromProtobuf for $n {
            #[allow(unused_imports)]
            fn update_from_protobuf(&mut self, new_value: ::protobuf_core::FieldValue<&[u8]>) -> ::std::result::Result<(), ::std::io::Error> {
                use ::protobuf_core::{AsRefExtProtobuf, FieldValue};
                use ::std::result::Result::{Ok, Err};
                use $crate::proto::UpdateFromProtobuf;
                let FieldValue::Len(raw) = new_value else {
                    return Err(std::io::Error::other("incorrect wire type"));
                };
                for field in raw.read_protobuf_fields() {
                    match field {
                        Ok(field) => match field.field_number.as_u32() {
                            $(
                                $fnum => {
                                    <$fty as UpdateFromProtobuf>::update_from_protobuf(&mut self.$fname, field.value).map_err(
                                        |e| ::std::io::Error::other(format!("invalid encoding for {}: {}", ::std::stringify!($fname), e))
                                    )?;
                                }
                            ),*
                            _ => {
                                // We just ignore field numbers that we don't recognize.
                            },
                        }
                        Err(err) => return Err(::std::io::Error::other(err)),
                    }
                }
                Ok(())
            }
        }
    };
}

pub(crate) use protobuf_struct;
