mod method;
mod token;

use crate::core::request_parser::method::MethodError;
use thiserror::Error;

pub enum Event<'a> {
    Method(&'a [u8]),
    MethodComplete,
}

pub enum Status {
    Complete,
    Incomplete,
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error(transparent)]
    Method(#[from] MethodError),
}

struct RequestParser {}

impl RequestParser {}
