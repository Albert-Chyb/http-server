mod method;
mod parser;
mod path_segment;
mod query;
mod scanner;
mod slash;
mod target;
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
