#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EnumID(u64);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Enum {
    id: EnumID,
}
