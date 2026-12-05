mod method;
mod parser;
mod scanner;
mod token;

use crate::core::request_parser::method::MethodError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error(transparent)]
    Method(#[from] MethodError),
}

struct RequestParser {}

impl RequestParser {}
