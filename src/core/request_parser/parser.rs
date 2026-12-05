pub trait PushParser {
    type Status;
    type Error;

    fn feed<'a>(
        &mut self,
        input: &mut &'a [u8],
        emit: &mut impl FnMut(Event<'a>),
    ) -> Result<Self::Status, Self::Error>;
}

pub enum Event<'a> {
    Method(&'a [u8]),
    MethodComplete,
}

pub enum Status {
    Complete,
    Incomplete,
}
