use crate::core::request_parser::parser::Status;
use crate::core::request_parser::parser::{Event, PushParser};
use crate::core::request_parser::token::is_valid_token;
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum MethodError {
    #[error("HTTP method cannot be empty")]
    Empty,

    #[error("Invalid HTTP method byte 0x{byte:02X} at offset {offset}")]
    InvalidCharacter { byte: u8, offset: usize },

    #[error("HTTP method exceeds the maximum length of {limit} bytes")]
    TooLong { limit: usize },
}

const MAX_METHOD_LENGTH: usize = 64;

#[derive(Debug, Default)]
pub struct MethodParser {
    length: usize,
}

impl PushParser for MethodParser {
    type Status = Status;
    type Error = MethodError;

    fn feed<'a>(
        &mut self,
        input: &mut &'a [u8],
        emit: &mut impl FnMut(Event<'a>),
    ) -> Result<Self::Status, Self::Error> {
        let pos = input
            .iter()
            .position(|&b| !is_valid_token(b))
            .unwrap_or(input.len());

        let length = self.length.saturating_add(pos);

        if length > MAX_METHOD_LENGTH {
            return Err(MethodError::TooLong {
                limit: MAX_METHOD_LENGTH,
            });
        }

        if let Some(&byte) = input.get(pos) {
            if byte != b' ' {
                return Err(MethodError::InvalidCharacter {
                    byte,
                    offset: length,
                });
            }

            if length == 0 {
                return Err(MethodError::Empty);
            }
        }

        self.length = length;

        if pos > 0 {
            emit(Event::Method(&input[..pos]));
        }

        if pos == input.len() {
            *input = &[];
            return Ok(Status::Incomplete);
        }

        *input = &input[pos + 1..];

        emit(Event::MethodComplete);

        Ok(Status::Complete)
    }
}
