use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TokenError {
    #[error("Token cannot be empty")]
    Empty,

    #[error("Invalid token byte 0x{byte:02X} at offset {offset}")]
    InvalidCharacter { byte: u8, offset: usize },

    #[error("Token exceeds the maximum length of {limit} bytes")]
    TooLong { limit: usize },
}

#[derive(Debug, Clone, Copy)]
pub struct TokenConfig {
    pub delimiters: &'static [u8],
    pub max_length: usize,
    pub allow_empty: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenStatus {
    Incomplete,
    Complete(u8),
}

#[derive(Debug)]
pub struct TokenParser {
    config: TokenConfig,
    length: usize,
}

impl TokenParser {
    pub const fn new(config: TokenConfig) -> Self {
        Self { config, length: 0 }
    }

    pub fn feed<'a>(
        &mut self,
        input: &mut &'a [u8],
        mut emit: impl FnMut(&'a [u8]),
    ) -> Result<TokenStatus, TokenError> {
        let remaining = self.config.max_length - self.length;

        let scan_length = input.len().min(remaining.saturating_add(1));

        let pos = input[..scan_length]
            .iter()
            .position(|&b| !Self::is_valid_token(b))
            .unwrap_or(scan_length);

        if pos > remaining {
            return Err(TokenError::TooLong {
                limit: self.config.max_length,
            });
        }

        let length = self.length + pos;
        let delimiter = input.get(pos).copied();

        if let Some(byte) = delimiter {
            if !self.config.delimiters.contains(&byte) {
                return Err(TokenError::InvalidCharacter {
                    byte,
                    offset: length,
                });
            }

            if !self.config.allow_empty && length == 0 {
                return Err(TokenError::Empty);
            }
        }

        self.length = length;

        if pos > 0 {
            emit(&input[..pos]);
        }

        match delimiter {
            Some(byte) => {
                *input = &input[pos + 1..];
                Ok(TokenStatus::Complete(byte))
            }

            None => {
                *input = &[];
                Ok(TokenStatus::Incomplete)
            }
        }
    }

    pub fn reset(&mut self) {
        self.length = 0;
    }

    #[inline]
    fn is_valid_token(b: u8) -> bool {
        b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
    }
}
