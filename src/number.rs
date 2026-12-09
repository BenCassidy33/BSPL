#[derive(Debug, Clone, Copy)]
pub enum Number {
    Int(i128),
    UInt(u128),
    Float(f64),
}

macro_rules! impl_from_number {
    ($($ty:ty => $var:ident),* $(,)?) => {
        $(
            impl From<$ty> for Number {
                fn from(value: $ty) -> Self {
                    Self::$var(value.into())
                }
            }
        )*
    };
}

impl_from_number! {
    i8 => Int,
    i16 => Int,
    i32 => Int,
    i64 => Int,
    i128 => Int,

    u8 => UInt,
    u16 => UInt,
    u32 => UInt,
    u64 => UInt,
    u128 => UInt,

    f32 => Float,
    f64 => Float,
}
