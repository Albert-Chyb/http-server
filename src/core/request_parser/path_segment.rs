use crate::core::request_parser::parser::{Event, PushParser};
use crate::core::request_parser::scanner::{ByteScanner, ScanError, ScanStatus, ScannerConfig};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentStatus {
    Incomplete,
    NextSegment,
    QueryFollows,
    TargetComplete,
}

#[derive(Debug, Error)]
pub enum PathSegmentError {
    #[error(transparent)]
    Scan(#[from] ScanError),

    #[error("Unexpected path segment delimiter: 0x{byte:02X}")]
    UnexpectedByte { byte: u8 },
}

#[derive(Debug)]
pub struct PathSegmentParser {
    scanner: ByteScanner,
}

impl PathSegmentParser {
    const CONFIG: ScannerConfig = ScannerConfig {
        is_valid: Self::is_valid_character,
        delimiters: b"/? ",
        max_length: 256,
        allow_empty: true,
    };

    fn is_valid_character(b: u8) -> bool {
        b.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@".contains(&b)
    }
}

impl Default for PathSegmentParser {
    fn default() -> Self {
        Self {
            scanner: ByteScanner::new(Self::CONFIG),
        }
    }
}

impl PushParser for PathSegmentParser {
    type Status = SegmentStatus;
    type Error = PathSegmentError;

    fn feed<'a>(
        &mut self,
        input: &mut &'a [u8],
        emit: &mut impl FnMut(Event<'a>),
    ) -> Result<Self::Status, Self::Error> {
        match self.scanner.scan(input, |bytes| {
            emit(Event::PathSegment(bytes));
        })? {
            ScanStatus::Incomplete => Ok(SegmentStatus::Incomplete),

            ScanStatus::Complete(b'/') => {
                self.scanner.reset();

                emit(Event::PathSegmentComplete);

                Ok(SegmentStatus::NextSegment)
            }

            ScanStatus::Complete(b' ') => {
                emit(Event::PathSegmentComplete);

                Ok(SegmentStatus::TargetComplete)
            }

            ScanStatus::Complete(b'?') => {
                emit(Event::PathSegmentComplete);

                Ok(SegmentStatus::QueryFollows)
            }

            ScanStatus::Complete(byte) => Err(PathSegmentError::UnexpectedByte { byte }),
        }
    }
}
