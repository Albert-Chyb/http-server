use crate::core::request_parser::parser::{Event, PushParser, Status};

#[derive(Debug, Default)]
pub struct SlashParser;

#[derive(Debug, thiserror::Error)]
pub enum SlashError {
    #[error("Expected '/', found byte 0x{byte:02X}")]
    UnexpectedCharacter { byte: u8 },
}

impl PushParser for SlashParser {
    type Status = Status;
    type Error = SlashError;

    fn feed<'a>(
        &mut self,
        input: &mut &'a [u8],
        _emit: &mut impl FnMut(Event<'a>),
    ) -> Result<Self::Status, Self::Error> {
        match input.first().copied() {
            Some(b'/') => {
                *input = &input[1..];

                Ok(Status::Complete)
            }

            Some(byte) => Err(SlashError::UnexpectedCharacter { byte }),

            None => Ok(Status::Incomplete),
        }
    }
}
