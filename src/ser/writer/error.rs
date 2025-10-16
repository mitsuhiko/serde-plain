#[derive(Debug)]
pub enum Error {
    /// A format error occurred
    Fmt(std::fmt::Error),

    /// An IO error occurred
    Io(std::io::Error),

    /// A different error occurred
    Plain(crate::error::Error),
}

impl Error {
    /// Return the underlying [`std::fmt::Error`] or panic.
    ///
    /// # Panics
    ///
    /// If the error is not a [`std::fmt::Error`].
    pub fn unwrap_fmt_err(self) -> std::fmt::Error {
        match self {
            Error::Fmt(error) => error,
            Error::Io(error) => panic!("{}", error),
            Error::Plain(error) => panic!("{}", error),
        }
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Fmt(error) => error.fmt(f),
            Error::Io(error) => error.fmt(f),
            Error::Plain(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Fmt(error) => error.source(),
            Error::Io(error) => error.source(),
            Error::Plain(error) => error.source(),
        }
    }
}

impl serde::ser::Error for Error {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Self::Plain(crate::error::Error::custom(msg))
    }
}
