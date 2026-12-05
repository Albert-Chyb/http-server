use crate::core::request_parser::parser::{Event, PushParser, Status};
use crate::core::request_parser::path_segment::{
    PathSegmentError, PathSegmentParser, SegmentStatus,
};
use crate::core::request_parser::query::{QueryError, QueryParser};
use crate::core::request_parser::slash::{SlashError, SlashParser};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TargetError {
    #[error("Invalid path start: {0}")]
    Slash(#[from] SlashError),

    #[error("Invalid path segment: {0}")]
    Segment(#[from] PathSegmentError),

    #[error("Invalid query: {0}")]
    Query(#[from] QueryError),
}

#[derive(Debug)]
enum TargetState {
    Slash(SlashParser),
    Segment(PathSegmentParser),
    Query(QueryParser),
    Complete,
}

#[derive(Debug)]
pub struct TargetParser {
    state: TargetState,
}

impl Default for TargetParser {
    fn default() -> Self {
        Self {
            state: TargetState::Slash(SlashParser),
        }
    }
}

impl PushParser for TargetParser {
    type Status = Status;
    type Error = TargetError;

    fn feed<'a>(
        &mut self,
        input: &mut &'a [u8],
        emit: &mut impl FnMut(Event<'a>),
    ) -> Result<Self::Status, Self::Error> {
        loop {
            match &mut self.state {
                TargetState::Slash(parser) => match parser.feed(input, emit)? {
                    Status::Incomplete => {
                        return Ok(Status::Incomplete);
                    }

                    Status::Complete => {
                        self.state = TargetState::Segment(PathSegmentParser::default());
                    }
                },

                TargetState::Segment(parser) => match parser.feed(input, emit)? {
                    SegmentStatus::Incomplete => {
                        return Ok(Status::Incomplete);
                    }

                    SegmentStatus::NextSegment => {
                        continue;
                    }

                    SegmentStatus::TargetComplete => {
                        self.state = TargetState::Complete;

                        emit(Event::PathComplete);
                        emit(Event::TargetComplete);
                    }

                    SegmentStatus::QueryFollows => {
                        self.state = TargetState::Query(QueryParser::default());

                        emit(Event::PathComplete);
                    }
                },

                TargetState::Complete => {
                    return Ok(Status::Complete);
                }

                TargetState::Query(parser) => match parser.feed(input, emit)? {
                    Status::Incomplete => {
                        return Ok(Status::Incomplete);
                    }

                    Status::Complete => {
                        self.state = TargetState::Complete;

                        emit(Event::TargetComplete);
                    }
                },
            }
        }
    }
}
