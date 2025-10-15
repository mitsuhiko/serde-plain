use serde::ser;

use crate::error::Error;

/// Serialize the given data value as a plain [`String`].
///
/// This serializes an object with the [`Serializer`] into a [`String`] and then
/// returns it. This requires that the type is a simple one (integer, string,
/// etc.).
///
/// ```rust
/// # #[macro_use] extern crate serde_derive;
/// use serde::Serialize;
///
/// #[derive(Serialize)]
/// enum MyEnum {
///     VariantA,
///     VariantB,
/// }
///
/// assert_eq!("VariantA", serde_plain::to_string(&MyEnum::VariantA).unwrap());
/// assert_eq!("VariantB", serde_plain::to_string(&MyEnum::VariantB).unwrap());
/// ```
pub fn to_string<T: ser::Serialize>(value: &T) -> Result<String, Error> {
    to_vec(value).map(|bytes|
        // Safety: we only write valid UTF-8 sequences to the writer (since we use the
        // std::fmt::Display impl of the types)
        unsafe { String::from_utf8_unchecked(bytes) })
}

/// Serialize the given data value as a UTF-8 byte sequence.
///
/// This serializes an object with the [`Serializer`] into a [`Vec`] and then
/// returns it. This requires that the type is a simple one (integer, string,
/// etc.).
///
/// ```rust
/// # #[macro_use] extern crate serde_derive;
/// use serde::Serialize;
///
/// #[derive(Serialize)]
/// enum MyEnum {
///     VariantA,
///     VariantB,
/// }
///
/// assert_eq!(b"VariantA".as_slice(), serde_plain::to_vec(&MyEnum::VariantA).unwrap());
/// assert_eq!(b"VariantB".as_slice(), serde_plain::to_vec(&MyEnum::VariantB).unwrap());
/// ```
pub fn to_vec<T: ser::Serialize>(value: &T) -> Result<Vec<u8>, Error> {
    let mut writer = Vec::new();
    to_writer(&mut writer, value).map(|()| writer)
}

/// Serialize the given data value as a UTF-8 byte sequence.
///
/// This serializes an object with the [`Serializer`] into the provided writer that implements
/// [`std::io::Write`]. This requires that the type is a simple one (integer, string,
/// etc.).
///
/// ```rust
/// # #[macro_use] extern crate serde_derive;
/// use serde::Serialize;
///
/// #[derive(Serialize)]
/// enum MyEnum {
///     VariantA,
///     VariantB,
/// }
///
/// let mut buf = Vec::new();
///
/// serde_plain::to_writer(&mut buf, &MyEnum::VariantA).unwrap();
/// buf.push(b'\n');
/// serde_plain::to_writer(&mut buf, &MyEnum::VariantB).unwrap();
///
/// // Safety: serde_plain guaranttess only UTF-8 sequences will be written to the buffer
/// let s = unsafe { String::from_utf8_unchecked(buf) };
///
/// assert_eq!("VariantA\nVariantB", s.as_str());
/// ```
pub fn to_writer<W: std::io::Write, T: ser::Serialize>(writer: W, value: &T) -> Result<(), Error> {
    value.serialize(Serializer::new(writer))
}

/// A Serializer that uses the [`std::fmt::Display`] impl to write into a [`std::io::Write`]
/// buffer.
pub struct Serializer<W>(W);

impl<W: std::io::Write> Serializer<W> {
    /// Create a new [`Serializer`] for the provided writer
    fn new(buffer: W) -> Self {
        Self(buffer)
    }

    /// Write the provided value into the writer (used by the [`serialize_as_write`] macro).
    fn write(mut self, value: impl std::fmt::Display) -> Result<(), Error> {
        self.0
            .write_fmt(format_args!("{value}"))
            .map_err(Error::WriteFailed)
    }

    /// Write the provided string into the writer.
    fn write_str(mut self, value: &str) -> Result<(), Error> {
        self.0
            .write_all(value.as_bytes())
            .map_err(Error::WriteFailed)
    }
}

macro_rules! serialize_as_write {
    ($($ty:ty => $meth:ident,)*) => {
        $(fn $meth(self, v: $ty) -> Result<Self::Ok, Self::Error> { self.write(v) })*
    };
}

impl<W: std::io::Write> ser::Serializer for Serializer<W> {
    type Ok = ();

    type Error = Error;

    type SerializeSeq = ser::Impossible<Self::Ok, Self::Error>;
    type SerializeTuple = ser::Impossible<Self::Ok, Self::Error>;
    type SerializeTupleStruct = ser::Impossible<Self::Ok, Self::Error>;
    type SerializeTupleVariant = ser::Impossible<Self::Ok, Self::Error>;
    type SerializeMap = ser::Impossible<Self::Ok, Self::Error>;
    type SerializeStruct = ser::Impossible<Self::Ok, Self::Error>;
    type SerializeStructVariant = ser::Impossible<Self::Ok, Self::Error>;

    serialize_as_write! {
        bool => serialize_bool,
        u8  => serialize_u8,
        u16 => serialize_u16,
        u32 => serialize_u32,
        u64 => serialize_u64,
        i8  => serialize_i8,
        i16 => serialize_i16,
        i32 => serialize_i32,
        i64 => serialize_i64,
        f32 => serialize_f32,
        f64 => serialize_f64,
        char => serialize_char,
        &str => serialize_str,
    }

    fn serialize_bytes(self, _value: &[u8]) -> Result<Self::Ok, Self::Error> {
        Err(Error::ImpossibleSerialization("bytes"))
    }

    fn serialize_unit(self) -> Result<Self::Ok, Self::Error> {
        Ok(())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Self::Error> {
        Err(Error::ImpossibleSerialization("unit struct"))
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<Self::Ok, Self::Error> {
        self.write_str(variant)
    }

    fn serialize_newtype_struct<T: ?Sized + ser::Serialize>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Self::Error> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: ?Sized + ser::Serialize>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<Self::Ok, Self::Error> {
        Err(Error::ImpossibleSerialization("newtype variant"))
    }

    fn serialize_none(self) -> Result<Self::Ok, Self::Error> {
        Ok(())
    }

    fn serialize_some<T: ?Sized + ser::Serialize>(
        self,
        value: &T,
    ) -> Result<Self::Ok, Self::Error> {
        value.serialize(self)
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Self::Error> {
        Err(Error::ImpossibleSerialization("seq"))
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Self::Error> {
        Err(Self::Error::ImpossibleSerialization("tuple"))
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Self::Error> {
        Err(Error::ImpossibleSerialization("tuple struct"))
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Self::Error> {
        Err(Error::ImpossibleSerialization("tuple variant"))
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Self::Error> {
        Err(Error::ImpossibleSerialization("map"))
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Self::Error> {
        Err(Error::ImpossibleSerialization("struct"))
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Self::Error> {
        Err(Error::ImpossibleSerialization("struct variant"))
    }
}
