use crate::core::request_parser::parser::{Event, PushParser, Status};
use crate::core::request_parser::scanner::{ByteScanner, ScanError, ScanStatus, ScannerConfig};
use crate::core::request_parser::token::{TokenConfig, TokenError, TokenParser, TokenStatus};
use thiserror::Error;

const METHOD_CONFIG: TokenConfig = TokenConfig {
    delimiters: b" ",
    max_length: 64,
    allow_empty: false,
};

#[derive(Debug, Error)]
pub enum MethodError {
    #[error("Invalid HTTP method: {0}")]
    Scan(#[from] ScanError),
}

#[derive(Debug)]
pub struct MethodParser {
    scanner: ByteScanner,
}

impl MethodParser {
    const CONFIG: ScannerConfig = ScannerConfig {
        is_valid: Self::is_valid_character,
        delimiters: b" ",
        max_length: 64,
        allow_empty: false,
    };

    fn is_valid_character(b: u8) -> bool {
        b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b)
    }
}

impl Default for MethodParser {
    fn default() -> Self {
        Self {
            scanner: ByteScanner::new(Self::CONFIG),
        }
    }
}

impl PushParser for MethodParser {
    type Status = Status;
    type Error = MethodError;

    fn feed<'a>(
        &mut self,
        input: &mut &'a [u8],
        emit: &mut impl FnMut(Event<'a>),
    ) -> Result<Self::Status, Self::Error> {
        match self.scanner.scan(input, |bytes| {
            emit(Event::Method(bytes));
        })? {
            ScanStatus::Incomplete => Ok(Status::Incomplete),

            ScanStatus::Complete(_) => {
                emit(Event::MethodComplete);

                Ok(Status::Complete)
            }
        }
    }
}
