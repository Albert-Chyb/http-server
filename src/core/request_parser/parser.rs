pub trait PushParser {
    type Status;
    type Error;

    fn feed<'a>(
        &mut self,
        input: &mut &'a [u8],
        emit: &mut impl FnMut(Event<'a>),
    ) -> Result<Self::Status, Self::Error>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event<'a> {
    // Method
    Method(&'a [u8]),
    MethodComplete,

    // Request target
    PathSegment(&'a [u8]),
    PathSegmentComplete,
    PathComplete,
    TargetComplete,

    // Query parameter events
    QueryKey(&'a [u8]),
    QueryKeyComplete,

    QueryValue(&'a [u8]),
    QueryValueComplete,

    QueryParamComplete,
    QueryComplete,
}
pub enum Status {
    Complete,
    Incomplete,
}
