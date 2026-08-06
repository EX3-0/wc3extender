pub mod common;
pub mod doodads;
pub mod io;
pub mod map_info;
pub mod object_data;
pub mod random_tables;
pub mod records;
pub mod version;
pub mod wts;

pub use common::{Color, Point, Vector2, Vector3, Version};
pub use doodads::{DoodadData, MapDoodads, SpecialDoodadData};
pub use io::{Error, Reader, Result, Writer};
pub use map_info::MapInfo;
pub use object_data::{
    Modification, ModificationValue, ObjectData, ObjectDataKind, ObjectModifications,
};
pub use random_tables::{
    RandomItemSet, RandomItemSetItem, RandomItemTable, RandomUnitSet, RandomUnitTable,
};
pub use records::{ForceData, PlayerData, TechData, UpgradeData};
pub use version::{MapInfoFormatVersion, ObjectDataFormatVersion};
pub use wts::{TriggerString, TriggerStrings};
