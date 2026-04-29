use crate::providers::Message;

#[derive(Clone, Debug)]
pub enum Action {
    Submit(Vec<Message>),
    Chunk(String),
    StreamDone,
    StreamError(String),
    Quit,
    Navigate(Route),
    PopScreen,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Settings,
    NewSession,
}
