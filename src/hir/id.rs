use std::sync::atomic::AtomicU64;

pub type BindingIDType = u64;
pub struct BindingID(BindingIDType);

impl BindingID {
    pub fn id(&self) -> BindingIDType {
        self.0
    }
}

#[derive(Default)]
pub struct BindingIDGenerator {
    next: BindingIDType,
}

impl BindingIDGenerator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next(&mut self) -> BindingID {
        let id = BindingID(self.next);
        self.next += 1;
        id
    }
}
