
use super::io::{Reader, Result, Writer};
use super::version::MapInfoFormatVersion;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RandomUnitSet {
    pub chance: i32,
    pub unit_ids: Vec<i32>,
}

impl RandomUnitSet {
    pub fn read(
        reader: &mut Reader,
        _format_version: MapInfoFormatVersion,
        set_size: usize,
    ) -> Result<Self> {
        let chance = reader.read_i32()?;
        let mut unit_ids = Vec::with_capacity(set_size);
        for _ in 0..set_size {
            unit_ids.push(reader.read_i32()?);
        }
        Ok(Self { chance, unit_ids })
    }

    pub fn write(&self, writer: &mut Writer, _format_version: MapInfoFormatVersion) -> Result<()> {
        writer.write_i32(self.chance);
        for &id in &self.unit_ids {
            writer.write_i32(id);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RandomUnitTable {
    pub index: i32,
    pub name: String,
    pub types: Vec<i32>,
    pub unit_sets: Vec<RandomUnitSet>,
}

impl RandomUnitTable {
    pub fn read(reader: &mut Reader, format_version: MapInfoFormatVersion) -> Result<Self> {
        let index = reader.read_i32()?;
        let name = reader.read_chars()?;
        let type_count = reader.read_i32()?;
        let mut types = Vec::with_capacity(type_count.max(0) as usize);
        for _ in 0..type_count {
            types.push(reader.read_i32()?);
        }
        let set_count = reader.read_i32()?;
        let mut unit_sets = Vec::with_capacity(set_count.max(0) as usize);
        for _ in 0..set_count {
            unit_sets.push(RandomUnitSet::read(
                reader,
                format_version,
                type_count.max(0) as usize,
            )?);
        }
        Ok(Self {
            index,
            name,
            types,
            unit_sets,
        })
    }

    pub fn write(&self, writer: &mut Writer, format_version: MapInfoFormatVersion) -> Result<()> {
        writer.write_i32(self.index);
        writer.write_cstring(Some(&self.name))?;
        writer.write_i32(self.types.len() as i32);
        for &t in &self.types {
            writer.write_i32(t);
        }
        writer.write_i32(self.unit_sets.len() as i32);
        for set in &self.unit_sets {
            set.write(writer, format_version)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RandomItemSetItem {
    pub chance: i32,
    pub item_id: i32,
}

impl RandomItemSetItem {
    pub fn read_w3i(reader: &mut Reader, _format_version: MapInfoFormatVersion) -> Result<Self> {
        let chance = reader.read_i32()?;
        let item_id = reader.read_i32()?;
        Ok(Self { chance, item_id })
    }

    pub fn read_doodad(
        reader: &mut Reader,
        _format_version: i32,
        _sub_version: i32,
        _use_new_format: bool,
    ) -> Result<Self> {
        let item_id = reader.read_i32()?;
        let chance = reader.read_i32()?;
        Ok(Self { chance, item_id })
    }

    pub fn write_w3i(&self, writer: &mut Writer, _format_version: MapInfoFormatVersion) {
        writer.write_i32(self.chance);
        writer.write_i32(self.item_id);
    }

    pub fn write_doodad(
        &self,
        writer: &mut Writer,
        _format_version: i32,
        _sub_version: i32,
        _use_new_format: bool,
    ) {
        writer.write_i32(self.item_id);
        writer.write_i32(self.chance);
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RandomItemSet {
    pub items: Vec<RandomItemSetItem>,
}

impl RandomItemSet {
    pub fn read_w3i(reader: &mut Reader, format_version: MapInfoFormatVersion) -> Result<Self> {
        let count = reader.read_i32()?;
        let mut items = Vec::with_capacity(count.max(0) as usize);
        for _ in 0..count {
            items.push(RandomItemSetItem::read_w3i(reader, format_version)?);
        }
        Ok(Self { items })
    }

    pub fn read_doodad(
        reader: &mut Reader,
        format_version: i32,
        sub_version: i32,
        use_new_format: bool,
    ) -> Result<Self> {
        let count = reader.read_i32()?;
        let mut items = Vec::with_capacity(count.max(0) as usize);
        for _ in 0..count {
            items.push(RandomItemSetItem::read_doodad(
                reader,
                format_version,
                sub_version,
                use_new_format,
            )?);
        }
        Ok(Self { items })
    }

    pub fn write_w3i(&self, writer: &mut Writer, format_version: MapInfoFormatVersion) {
        writer.write_i32(self.items.len() as i32);
        for item in &self.items {
            item.write_w3i(writer, format_version);
        }
    }

    pub fn write_doodad(
        &self,
        writer: &mut Writer,
        format_version: i32,
        sub_version: i32,
        use_new_format: bool,
    ) {
        writer.write_i32(self.items.len() as i32);
        for item in &self.items {
            item.write_doodad(writer, format_version, sub_version, use_new_format);
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RandomItemTable {
    pub index: i32,
    pub name: String,
    pub item_sets: Vec<RandomItemSet>,
}

impl RandomItemTable {
    pub fn read(reader: &mut Reader, format_version: MapInfoFormatVersion) -> Result<Self> {
        let index = reader.read_i32()?;
        let name = reader.read_chars()?;
        let count = reader.read_i32()?;
        let mut item_sets = Vec::with_capacity(count.max(0) as usize);
        for _ in 0..count {
            item_sets.push(RandomItemSet::read_w3i(reader, format_version)?);
        }
        Ok(Self {
            index,
            name,
            item_sets,
        })
    }

    pub fn write(&self, writer: &mut Writer, format_version: MapInfoFormatVersion) -> Result<()> {
        writer.write_i32(self.index);
        writer.write_cstring(Some(&self.name))?;
        writer.write_i32(self.item_sets.len() as i32);
        for set in &self.item_sets {
            set.write_w3i(writer, format_version);
        }
        Ok(())
    }
}
