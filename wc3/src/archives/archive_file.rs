use core::ffi::CStr;
use std::ffi::CString;

use super::errors::ArchiveReadError;
use super::mount::DEFAULT_MPQ_OPEN_FLAGS;
use super::storm;

struct OpenArchive(usize);

impl Drop for OpenArchive {
    fn drop(&mut self) {
        storm::close_archive(self.0);
    }
}

struct OpenFile(usize);

impl Drop for OpenFile {
    fn drop(&mut self) {
        storm::close_file(self.0);
    }
}

pub fn read_file_from_archive_path_cstr(
    archive_path: &CStr,
    inner_name: &CStr,
) -> Result<Vec<u8>, ArchiveReadError> {
    let archive = storm::open_archive(archive_path, 0, DEFAULT_MPQ_OPEN_FLAGS)
        .ok_or(ArchiveReadError::ArchiveOpenFailed)?;
    let archive = OpenArchive(archive);

    let file = storm::open_file_ex(archive.0, inner_name, storm::DEFAULT_OPEN_FILE_MODE)
        .ok_or(ArchiveReadError::FileNotFound)?;
    let file = OpenFile(file);

    let size = storm::get_file_size(file.0).ok_or(ArchiveReadError::ReadFailed)?;

    let mut buffer = vec![0u8; size as usize];
    let read = storm::read_file(file.0, &mut buffer).ok_or(ArchiveReadError::ReadFailed)?;
    buffer.truncate(read);

    Ok(buffer)
}

pub fn read_file_from_archive_path(
    archive_path: &str,
    inner_name: &str,
) -> Result<Vec<u8>, ArchiveReadError> {
    let archive_path = CString::new(archive_path).map_err(|_| ArchiveReadError::InteriorNul)?;
    let inner_name = CString::new(inner_name).map_err(|_| ArchiveReadError::InteriorNul)?;
    read_file_from_archive_path_cstr(&archive_path, &inner_name)
}
