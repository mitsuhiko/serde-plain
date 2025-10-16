mod error;

pub use error::Error;

use serde::ser;

/// Serialize the given data value as a plain string.
///
/// This serializes an object with the [`Serializer`] into a [`std::fmt::Write`] buffer. This
/// requires that the type is a simple one (integer, string, etc.).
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
/// let mut buf = String::new();
/// serde_plain::to_fmt_writer(&mut buf, &MyEnum::VariantA).unwrap();
/// assert_eq!("VariantA", buf.as_str());
/// buf.clear();
///
/// serde_plain::to_fmt_writer(&mut buf, &MyEnum::VariantB).unwrap();
/// assert_eq!("VariantB", buf.as_str());
/// buf.clear();
///
/// buf.push_str("variants:\n - ");
/// serde_plain::to_fmt_writer(&mut buf, &MyEnum::VariantA).unwrap();
/// buf.push_str("\n - ");
/// serde_plain::to_fmt_writer(&mut buf, &MyEnum::VariantB).unwrap();
/// buf.push('\n');
/// assert_eq!(buf.as_str(), "\
/// variants:
///  - VariantA
///  - VariantB
/// ");
/// ```
pub fn to_fmt_writer<W, T>(writer: W, value: &T) -> Result<(), Error>
where
    W: std::fmt::Write,
    T: serde::Serialize,
{
    value.serialize(Serializer::new(writer))
}

/// Serialize the given data value as a plain string.
///
/// This serializes an object with the [`Serializer`] into a [`std::io::Write`] object. This
/// requires that the type is a simple one (integer, string, etc.).
///
/// Warning: may cause many small writes so if you are writing to a [`std::fs::File`] or similar,
/// consider wrapping it in a [`std::io::BufWriter`].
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
/// serde_plain::to_io_writer(&mut buf, &MyEnum::VariantA).unwrap();
/// assert_eq!(b"VariantA", buf.as_slice());
/// buf.clear();
///
/// serde_plain::to_io_writer(&mut buf, &MyEnum::VariantB).unwrap();
/// assert_eq!(b"VariantB", buf.as_slice());
/// buf.clear();
///
/// buf.extend_from_slice(b"variants:\n - ");
/// serde_plain::to_io_writer(&mut buf, &MyEnum::VariantA).unwrap();
/// buf.extend_from_slice(b"\n - ");
/// serde_plain::to_io_writer(&mut buf, &MyEnum::VariantB).unwrap();
/// buf.push(b'\n');
/// assert_eq!(buf.as_slice(), b"\
/// variants:
///  - VariantA
///  - VariantB
/// ");
/// ```
pub fn to_io_writer<W, T>(writer: W, value: &T) -> Result<(), Error>
where
    W: std::io::Write,
    T: serde::Serialize,
{
    let mut output = IoAdapter::new(writer);
    value
        .serialize(Serializer::new(&mut output))
        // return saved IO errors
        .map_err(|err| match output.error {
            Ok(()) => err,
            Err(err) => Error::Io(err),
        })
}

/// A [`serde::ser::Serializer`] over [`std::fmt::Write`] buffers that writes plain strings
pub struct Serializer<W> {
    writer: W,
}

macro_rules! serialize_as_writer {
    ($($ty:ty => $meth:ident,)*) => {
        $(fn $meth(mut self, v: $ty) -> Result<Self::Ok, Self::Error> {
            use std::fmt::Write;
            self.write_fmt(format_args!("{v}")).map_err(Self::Error::Fmt)
        })*
    };
}

impl<W: std::fmt::Write> ser::Serializer for Serializer<W> {
    type Ok = ();
    type Error = Error;
    type SerializeSeq = ser::Impossible<Self::Ok, Error>;
    type SerializeTuple = ser::Impossible<Self::Ok, Error>;
    type SerializeTupleStruct = ser::Impossible<Self::Ok, Error>;
    type SerializeTupleVariant = ser::Impossible<Self::Ok, Error>;
    type SerializeMap = ser::Impossible<Self::Ok, Error>;
    type SerializeStruct = ser::Impossible<Self::Ok, Error>;
    type SerializeStructVariant = ser::Impossible<Self::Ok, Error>;

    serialize_as_writer! {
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

    fn serialize_bytes(self, _value: &[u8]) -> Result<Self::Ok, Error> {
        Err(Error::Plain(crate::error::Error::ImpossibleSerialization(
            "bytes",
        )))
    }

    fn serialize_unit(self) -> Result<Self::Ok, Error> {
        Ok(())
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Self::Ok, Error> {
        Err(Error::Plain(crate::error::Error::ImpossibleSerialization(
            "unit struct",
        )))
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        variant: &'static str,
    ) -> Result<Self::Ok, Error> {
        self.serialize_str(variant)
    }

    fn serialize_newtype_struct<T: ?Sized + ser::Serialize>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Self::Ok, Error> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: ?Sized + ser::Serialize>(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _value: &T,
    ) -> Result<Self::Ok, Error> {
        Err(Error::Plain(crate::error::Error::ImpossibleSerialization(
            "newtype variant",
        )))
    }

    fn serialize_none(self) -> Result<Self::Ok, Error> {
        Ok(())
    }

    fn serialize_some<T: ?Sized + ser::Serialize>(self, value: &T) -> Result<Self::Ok, Error> {
        value.serialize(self)
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Self::SerializeSeq, Error> {
        Err(Error::Plain(crate::error::Error::ImpossibleSerialization(
            "seq",
        )))
    }

    fn serialize_tuple(self, _len: usize) -> Result<Self::SerializeTuple, Error> {
        Err(Error::Plain(crate::error::Error::ImpossibleSerialization(
            "tuple",
        )))
    }

    fn serialize_tuple_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleStruct, Error> {
        Err(Error::Plain(crate::error::Error::ImpossibleSerialization(
            "tuple struct",
        )))
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, Error> {
        Err(Error::Plain(crate::error::Error::ImpossibleSerialization(
            "tuple variant",
        )))
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Self::SerializeMap, Error> {
        Err(Error::Plain(crate::error::Error::ImpossibleSerialization(
            "map",
        )))
    }

    fn serialize_struct(
        self,
        _name: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStruct, Error> {
        Err(Error::Plain(crate::error::Error::ImpossibleSerialization(
            "struct",
        )))
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _variant_index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeStructVariant, Error> {
        Err(Error::Plain(crate::error::Error::ImpossibleSerialization(
            "struct variant",
        )))
    }
}

impl<W: std::fmt::Write> Serializer<W> {
    /// Create a new [`Serializer`] based on a [`std::fmt::Write`] buffer.
    pub fn new(writer: W) -> Self {
        Self { writer }
    }
}

impl<W: std::fmt::Write> std::fmt::Write for Serializer<W> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.writer.write_str(s)
    }

    fn write_char(&mut self, c: char) -> std::fmt::Result {
        self.writer.write_char(c)
    }

    fn write_fmt(&mut self, args: std::fmt::Arguments<'_>) -> std::fmt::Result {
        self.writer.write_fmt(args)
    }
}

/// Adapter that turns an [`std::io::Write`] into a [`std::fmt::Write`]
struct IoAdapter<W> {
    writer: W,
    error: std::io::Result<()>,
}

impl<W: std::io::Write> IoAdapter<W> {
    fn new(writer: W) -> Self {
        Self {
            writer,
            error: Ok(()),
        }
    }
}

impl<W: std::io::Write> std::fmt::Write for &mut IoAdapter<W> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        self.writer.write_all(s.as_bytes()).map_err(|err| {
            self.error = Err(err);
            std::fmt::Error
        })
    }

    fn write_fmt(&mut self, args: std::fmt::Arguments<'_>) -> std::fmt::Result {
        self.writer.write_fmt(args).map_err(|err| {
            self.error = Err(err);
            std::fmt::Error
        })
    }
}
