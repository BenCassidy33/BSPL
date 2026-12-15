#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StructID(u64);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Struct {
    id: StructID
}
