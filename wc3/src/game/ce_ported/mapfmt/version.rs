
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MapInfoFormatVersion(pub i32);

impl MapInfoFormatVersion {
    pub const V8: Self = Self(8);
    pub const V10: Self = Self(10);
    pub const V11: Self = Self(11);
    pub const V15: Self = Self(15);
    pub const V18: Self = Self(18);
    pub const V23: Self = Self(23);
    pub const V24: Self = Self(24);
    pub const V25: Self = Self(25);
    pub const V26: Self = Self(26);
    pub const V27: Self = Self(27);
    pub const V28: Self = Self(28);
    pub const V31: Self = Self(31);

    pub const ROC: Self = Self::V18;
    pub const TFT: Self = Self::V25;
    pub const LUA: Self = Self::V28;
    pub const REFORGED: Self = Self::V31;

    pub const fn value(self) -> i32 {
        self.0
    }
}

impl From<i32> for MapInfoFormatVersion {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<MapInfoFormatVersion> for i32 {
    fn from(value: MapInfoFormatVersion) -> Self {
        value.0
    }
}

impl fmt::Display for MapInfoFormatVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "v{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectDataFormatVersion(pub i32);

impl ObjectDataFormatVersion {
    pub const V1: Self = Self(1);
    pub const V2: Self = Self(2);
    pub const V3: Self = Self(3);

    pub const ROC: Self = Self::V1;
    pub const TFT: Self = Self::V2;
    pub const REFORGED: Self = Self::V3;

    pub const fn value(self) -> i32 {
        self.0
    }
}

impl From<i32> for ObjectDataFormatVersion {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<ObjectDataFormatVersion> for i32 {
    fn from(value: ObjectDataFormatVersion) -> Self {
        value.0
    }
}

impl fmt::Display for ObjectDataFormatVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "v{}", self.0)
    }
}
