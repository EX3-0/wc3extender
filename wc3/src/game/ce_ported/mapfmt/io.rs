
use std::fmt;

use super::common::Color;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    UnexpectedEof,
    InvalidData(String),
    InvalidOperation(String),
    InvalidArgument(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnexpectedEof => write!(
                f,
                "Reached end of the stream without encountering the expected data."
            ),
            Error::InvalidData(msg) => write!(f, "Invalid data: {msg}"),
            Error::InvalidOperation(msg) => write!(f, "Invalid operation: {msg}"),
            Error::InvalidArgument(msg) => write!(f, "Invalid argument: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn at_end(&self) -> bool {
        self.pos >= self.data.len()
    }

    pub fn seek(&mut self, pos: usize) {
        self.pos = pos;
    }

    pub fn seek_relative(&mut self, offset: isize) {
        self.pos = (self.pos as isize + offset) as usize;
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.pos.checked_add(n).ok_or(Error::UnexpectedEof)?;
        if end > self.data.len() {
            return Err(Error::UnexpectedEof);
        }
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    pub fn read_u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn read_byte(&mut self) -> Result<u8> {
        self.read_u8()
    }

    pub fn read_i32(&mut self) -> Result<i32> {
        let b = self.take(4)?;
        Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_u32(&mut self) -> Result<u32> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_f32(&mut self) -> Result<f32> {
        let b = self.take(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    pub fn read_char(&mut self) -> Result<char> {
        Ok(self.read_u8()? as char)
    }

    pub fn peek_char(&self) -> i32 {
        if self.pos >= self.data.len() {
            -1
        } else {
            self.data[self.pos] as i32
        }
    }

    pub fn read_chars(&mut self) -> Result<String> {
        let start = self.pos;
        loop {
            if self.pos >= self.data.len() {
                return Err(Error::InvalidData(
                    "Reached end of the stream without encountering a \\0 character \
                     to mark the end of the string."
                        .to_string(),
                ));
            }
            let byte = self.data[self.pos];
            self.pos += 1;
            if byte == 0 {
                break;
            }
        }
        let bytes = &self.data[start..self.pos - 1];
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    pub fn read_cstr_bytes(&mut self) -> Result<&'a [u8]> {
        let start = self.pos;
        loop {
            if self.pos >= self.data.len() {
                return Err(Error::InvalidData(
                    "Reached end of the stream without encountering a \\0 character \
                     to mark the end of the string."
                        .to_string(),
                ));
            }
            let byte = self.data[self.pos];
            self.pos += 1;
            if byte == 0 {
                break;
            }
        }
        Ok(&self.data[start..self.pos - 1])
    }

    pub fn read_color_bgra(&mut self) -> Result<Color> {
        let blue = self.read_u8()?;
        let green = self.read_u8()?;
        let red = self.read_u8()?;
        let alpha = self.read_u8()?;
        Ok(Color::from_argb(alpha, red, green, blue))
    }

    pub fn read_color_rgba(&mut self) -> Result<Color> {
        let red = self.read_u8()?;
        let green = self.read_u8()?;
        let blue = self.read_u8()?;
        let alpha = self.read_u8()?;
        Ok(Color::from_argb(alpha, red, green, blue))
    }
}

#[derive(Default)]
pub struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self { buf: Vec::new() }
    }

    pub fn with_capacity(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
        }
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.buf
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }

    pub fn write_u8(&mut self, value: u8) {
        self.buf.push(value);
    }

    pub fn write_byte(&mut self, value: u8) {
        self.write_u8(value);
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    pub fn write_i32(&mut self, value: i32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_u32(&mut self, value: u32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_f32(&mut self, value: f32) {
        self.buf.extend_from_slice(&value.to_le_bytes());
    }

    pub fn write_char(&mut self, value: char) {
        let mut buf = [0u8; 4];
        let encoded = value.encode_utf8(&mut buf);
        self.buf.extend_from_slice(encoded.as_bytes());
    }

    pub fn write_string(&mut self, s: Option<&str>, end_with_null: bool) -> Result<()> {
        let text = s.unwrap_or("");
        let mut last_was_null = false;
        for (idx, ch) in text.char_indices() {
            if last_was_null && ch != '\0' {
                return Err(Error::InvalidArgument(
                    "String is not allowed to contain \\0, unless it is the last character."
                        .to_string(),
                ));
            }
            if ch == '\0' && idx + ch.len_utf8() != text.len() {
                return Err(Error::InvalidArgument(
                    "String is not allowed to contain \\0, unless it is the last character."
                        .to_string(),
                ));
            }
            self.write_char(ch);
            last_was_null = ch == '\0';
        }
        if !last_was_null && end_with_null {
            self.write_char('\0');
        }
        Ok(())
    }

    pub fn write_cstring(&mut self, s: Option<&str>) -> Result<()> {
        self.write_string(s, true)
    }

    pub fn write_string_fixed(&mut self, s: Option<&str>, length: usize) -> Result<()> {
        let s = s.unwrap_or("");
        let char_count = s.chars().count();
        if char_count > length {
            return Err(Error::InvalidArgument(
                "String is longer than the fixed length.".to_string(),
            ));
        }
        for ch in s.chars() {
            self.write_char(ch);
        }
        for _ in 0..(length - char_count) {
            self.write_char('\0');
        }
        Ok(())
    }
}
