
use super::common::Vector2;
use super::io::{Reader, Result, Writer};
use super::version::MapInfoFormatVersion;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayerData {
    pub id: i32,
    pub controller: i32,
    pub race: i32,
    pub flags: i32,
    pub name: String,
    pub start_position: Vector2,
    pub ally_low_priority_flags: i32,
    pub ally_high_priority_flags: i32,
    pub enemy_low_priority_flags: i32,
    pub enemy_high_priority_flags: i32,
}

impl PlayerData {
    pub fn new(id: i32) -> Self {
        Self {
            id,
            name: format!("Player {}", id + 1),
            ..Default::default()
        }
    }

    pub fn read(reader: &mut Reader, format_version: MapInfoFormatVersion) -> Result<Self> {
        let id = reader.read_i32()?;
        let controller = reader.read_i32()?;
        let race = reader.read_i32()?;
        let flags = reader.read_i32()?;
        let name = reader.read_chars()?;
        let start_position = Vector2::new(reader.read_f32()?, reader.read_f32()?);
        let ally_low_priority_flags = reader.read_i32()?;
        let ally_high_priority_flags = reader.read_i32()?;

        let (enemy_low_priority_flags, enemy_high_priority_flags) =
            if format_version >= MapInfoFormatVersion::V31 {
                (reader.read_i32()?, reader.read_i32()?)
            } else {
                (0, 0)
            };

        Ok(Self {
            id,
            controller,
            race,
            flags,
            name,
            start_position,
            ally_low_priority_flags,
            ally_high_priority_flags,
            enemy_low_priority_flags,
            enemy_high_priority_flags,
        })
    }

    pub fn write(&self, writer: &mut Writer, format_version: MapInfoFormatVersion) -> Result<()> {
        writer.write_i32(self.id);
        writer.write_i32(self.controller);
        writer.write_i32(self.race);
        writer.write_i32(self.flags);
        writer.write_cstring(Some(&self.name))?;
        writer.write_f32(self.start_position.x);
        writer.write_f32(self.start_position.y);
        writer.write_i32(self.ally_low_priority_flags);
        writer.write_i32(self.ally_high_priority_flags);

        if format_version >= MapInfoFormatVersion::V31 {
            writer.write_i32(self.enemy_low_priority_flags);
            writer.write_i32(self.enemy_high_priority_flags);
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ForceData {
    pub flags: i32,
    pub players: i32,
    pub name: String,
}

impl ForceData {
    pub fn read(reader: &mut Reader, _format_version: MapInfoFormatVersion) -> Result<Self> {
        Ok(Self {
            flags: reader.read_i32()?,
            players: reader.read_i32()?,
            name: reader.read_chars()?,
        })
    }

    pub fn write(&self, writer: &mut Writer, _format_version: MapInfoFormatVersion) -> Result<()> {
        writer.write_i32(self.flags);
        writer.write_i32(self.players);
        writer.write_cstring(Some(&self.name))?;
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TechData {
    pub players: i32,
    pub id: i32,
}

impl TechData {
    pub fn read(reader: &mut Reader, _format_version: MapInfoFormatVersion) -> Result<Self> {
        Ok(Self {
            players: reader.read_i32()?,
            id: reader.read_i32()?,
        })
    }

    pub fn write(&self, writer: &mut Writer, _format_version: MapInfoFormatVersion) {
        writer.write_i32(self.players);
        writer.write_i32(self.id);
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UpgradeData {
    pub players: i32,
    pub id: i32,
    pub level: i32,
    pub availability: i32,
}

impl UpgradeData {
    pub fn read(reader: &mut Reader, _format_version: MapInfoFormatVersion) -> Result<Self> {
        Ok(Self {
            players: reader.read_i32()?,
            id: reader.read_i32()?,
            level: reader.read_i32()?,
            availability: reader.read_i32()?,
        })
    }

    pub fn write(&self, writer: &mut Writer, _format_version: MapInfoFormatVersion) {
        writer.write_i32(self.players);
        writer.write_i32(self.id);
        writer.write_i32(self.level);
        writer.write_i32(self.availability);
    }
}
