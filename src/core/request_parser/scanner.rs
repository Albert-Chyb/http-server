use thiserror::Error;

#[derive(Debug, Clone, Copy)]
pub struct ScannerConfig {
    pub is_valid: fn(u8) -> bool,
    pub delimiters: &'static [u8],
    pub max_length: usize,
    pub allow_empty: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanStatus {
    Incomplete,
    Complete(u8),
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ScanError {
    #[error("Byte sequence cannot be empty")]
    Empty,

    #[error("Invalid byte 0x{byte:02X} at offset {offset}")]
    InvalidCharacter { byte: u8, offset: usize },

    #[error("Byte sequence exceeds the maximum length of {limit} bytes")]
    TooLong { limit: usize },
}

#[derive(Debug)]
pub struct ByteScanner {
    config: ScannerConfig,
    length: usize,
}

impl ByteScanner {
    pub const fn new(config: ScannerConfig) -> Self {
        Self { config, length: 0 }
    }

    pub fn scan<'a>(
        &mut self,
        input: &mut &'a [u8],
        mut emit: impl FnMut(&'a [u8]),
    ) -> Result<ScanStatus, ScanError> {
        let remaining = self.config.max_length - self.length;

        let scan_length = input.len().min(remaining.saturating_add(1));

        let pos = input[..scan_length]
            .iter()
            .position(|&b| self.config.delimiters.contains(&b) || !(self.config.is_valid)(b))
            .unwrap_or(scan_length);

        if pos > remaining {
            return Err(ScanError::TooLong {
                limit: self.config.max_length,
            });
        }

        let length = self.length + pos;
        let delimiter = input.get(pos).copied();

        if let Some(byte) = delimiter {
            if !self.config.delimiters.contains(&byte) {
                return Err(ScanError::InvalidCharacter {
                    byte,
                    offset: length,
                });
            }

            if !self.config.allow_empty && length == 0 {
                return Err(ScanError::Empty);
            }
        }

        self.length = length;

        if pos > 0 {
            emit(&input[..pos]);
        }

        match delimiter {
            Some(byte) => {
                *input = &input[pos + 1..];

                Ok(ScanStatus::Complete(byte))
            }

            None => {
                *input = &[];

                Ok(ScanStatus::Incomplete)
            }
        }
    }

    pub fn reset(&mut self) {
        self.length = 0;
    }
}
