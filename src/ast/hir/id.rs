use std::ops::Add;

use derive_more::Constructor;
use serde::Serialize;

pub trait Id: Sized {
    fn from_usize(value: usize) -> Self;
}

#[derive(Debug, Default, Constructor, Serialize)]
pub struct IdGenerator {
    next: usize,
}

impl IdGenerator {
    pub fn next_id<I: Id>(&mut self) -> I {
        let id = I::from_usize(self.next);
        self.next += 1;
        id
    }
}
