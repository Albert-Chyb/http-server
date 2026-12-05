use crate::core::request_parser::parser::{Event, PushParser, Status};
use crate::core::request_parser::scanner::{ByteScanner, ScanError, ScanStatus, ScannerConfig};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum QueryError {
    #[error("Invalid query parameter key: {0}")]
    Key(#[source] ScanError),

    #[error("Invalid query parameter value: {0}")]
    Value(#[source] ScanError),

    #[error("Unexpected query byte 0x{byte:02X}")]
    UnexpectedByte { byte: u8 },
}

#[derive(Debug)]
enum QueryState {
    Key(ByteScanner),
    Value(ByteScanner),
    Complete,
}

#[derive(Debug)]
pub struct QueryParser {
    state: QueryState,
}

impl QueryParser {
    const KEY_CONFIG: ScannerConfig = ScannerConfig {
        is_valid: Self::is_valid_character,
        delimiters: b"=& ",
        max_length: 256,
        allow_empty: true,
    };

    const VALUE_CONFIG: ScannerConfig = ScannerConfig {
        is_valid: Self::is_valid_character,
        delimiters: b"& ",
        max_length: 2048,
        allow_empty: true,
    };

    fn is_valid_character(b: u8) -> bool {
        b.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@/?".contains(&b)
    }
}

impl Default for QueryParser {
    fn default() -> Self {
        Self {
            state: QueryState::Key(ByteScanner::new(Self::KEY_CONFIG)),
        }
    }
}

impl PushParser for QueryParser {
    type Status = Status;
    type Error = QueryError;

    fn feed<'a>(
        &mut self,
        input: &mut &'a [u8],
        emit: &mut impl FnMut(Event<'a>),
    ) -> Result<Self::Status, Self::Error> {
        loop {
            match &mut self.state {
                QueryState::Key(scanner) => {
                    let status = scanner
                        .scan(input, |bytes| {
                            emit(Event::QueryKey(bytes));
                        })
                        .map_err(QueryError::Key)?;

                    match status {
                        ScanStatus::Incomplete => {
                            return Ok(Status::Incomplete);
                        }

                        ScanStatus::Complete(b'=') => {
                            self.state = QueryState::Value(ByteScanner::new(Self::VALUE_CONFIG));

                            emit(Event::QueryKeyComplete);
                        }

                        ScanStatus::Complete(b'&') => {
                            scanner.reset();

                            emit(Event::QueryKeyComplete);
                            emit(Event::QueryParamComplete);
                        }

                        ScanStatus::Complete(b' ') => {
                            self.state = QueryState::Complete;

                            emit(Event::QueryKeyComplete);
                            emit(Event::QueryParamComplete);
                        }

                        ScanStatus::Complete(byte) => {
                            return Err(QueryError::UnexpectedByte { byte });
                        }
                    }
                }

                QueryState::Value(scanner) => {
                    let status = scanner
                        .scan(input, |bytes| {
                            emit(Event::QueryValue(bytes));
                        })
                        .map_err(QueryError::Value)?;

                    match status {
                        ScanStatus::Incomplete => {
                            return Ok(Status::Incomplete);
                        }

                        ScanStatus::Complete(b'&') => {
                            self.state = QueryState::Key(ByteScanner::new(Self::KEY_CONFIG));

                            emit(Event::QueryValueComplete);
                            emit(Event::QueryParamComplete);
                        }

                        ScanStatus::Complete(b' ') => {
                            self.state = QueryState::Complete;

                            emit(Event::QueryValueComplete);
                            emit(Event::QueryParamComplete);
                        }

                        ScanStatus::Complete(byte) => {
                            return Err(QueryError::UnexpectedByte { byte });
                        }
                    }
                }

                QueryState::Complete => {
                    emit(Event::QueryComplete);

                    return Ok(Status::Complete);
                }
            }
        }
    }
}
