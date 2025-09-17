pub mod book;
pub mod common;
pub mod trade;

pub use book::*;
pub use common::*;
pub use trade::*;

#[derive(Debug)]
pub enum Event {
    Trade(Trade),
    Book(Book),
}
