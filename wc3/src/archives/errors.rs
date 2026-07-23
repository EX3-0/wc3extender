use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MountError {
    InteriorNul,
    EngineRejected,
}

impl fmt::Display for MountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InteriorNul => f.write_str("path contains an interior NUL byte"),
            Self::EngineRejected => f.write_str("engine open-archive call failed"),
        }
    }
}

impl std::error::Error for MountError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveReadError {
    InteriorNul,
    ArchiveOpenFailed,
    FileNotFound,
    ReadFailed,
}

impl fmt::Display for ArchiveReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InteriorNul => f.write_str("path contains an interior NUL byte"),
            Self::ArchiveOpenFailed => f.write_str("failed to open the MPQ archive"),
            Self::FileNotFound => f.write_str("file was not found inside the archive"),
            Self::ReadFailed => f.write_str("failed to read the file from the archive"),
        }
    }
}

impl std::error::Error for ArchiveReadError {}
