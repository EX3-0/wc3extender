
use super::common::{Point, Vector3};
use super::io::{Error, Reader, Result, Writer};
use super::random_tables::RandomItemSet;

const DOO_SIGNATURE: i32 = 1_868_837_719;

#[derive(Debug, Clone, PartialEq)]
pub struct DoodadData {
    pub type_id: i32,
    pub variation: i32,
    pub position: Vector3,
    pub rotation: f32,
    pub scale: Vector3,
    pub skin_id: i32,
    pub map_item_table_id: i32,
    pub item_table_sets: Vec<RandomItemSet>,
    pub creation_number: i32,
    pub state: i32,
    pub life: u8,
}

impl Default for DoodadData {
    fn default() -> Self {
        Self {
            type_id: 0,
            variation: 0,
            position: Vector3::default(),
            rotation: 0.0,
            scale: Vector3::default(),
            skin_id: 0,
            map_item_table_id: -1,
            item_table_sets: Vec::new(),
            creation_number: 0,
            state: 0,
            life: 0,
        }
    }
}

impl DoodadData {
    pub fn read(
        reader: &mut Reader,
        format_version: i32,
        sub_version: i32,
    ) -> Result<(Self, bool)> {
        let type_id = reader.read_i32()?;
        let variation = reader.read_i32()?;
        let position = Vector3::new(reader.read_f32()?, reader.read_f32()?, reader.read_f32()?);
        let rotation = reader.read_f32()?;
        let scale = Vector3::new(reader.read_f32()?, reader.read_f32()?, reader.read_f32()?);

        let use_new_format = reader.peek_char() >= 32;
        let skin_id = if use_new_format {
            reader.read_i32()?
        } else {
            type_id
        };

        let state = if format_version > 6 {
            let state = reader.read_byte()? as i32;
            if state >= 8 {
                return Err(Error::InvalidData(format!("Invalid doodad state: {state}.")));
            }
            state
        } else {
            0
        };

        let life = reader.read_byte()?;

        let (map_item_table_id, item_table_sets) = if format_version == 8 {
            let map_item_table_id = reader.read_i32()?;
            let count = reader.read_i32()?;
            let item_table_sets = read_counted(count, || {
                RandomItemSet::read_doodad(reader, format_version, sub_version, use_new_format)
            })?;
            (map_item_table_id, item_table_sets)
        } else {
            (-1, Vec::new())
        };

        let creation_number = reader.read_i32()?;

        Ok((
            Self {
                type_id,
                variation,
                position,
                rotation,
                scale,
                skin_id,
                map_item_table_id,
                item_table_sets,
                creation_number,
                state,
                life,
            },
            use_new_format,
        ))
    }

    pub fn write(
        &self,
        writer: &mut Writer,
        format_version: i32,
        sub_version: i32,
        use_new_format: bool,
    ) -> Result<()> {
        writer.write_i32(self.type_id);
        writer.write_i32(self.variation);
        writer.write_f32(self.position.x);
        writer.write_f32(self.position.y);
        writer.write_f32(self.position.z);
        writer.write_f32(self.rotation);
        writer.write_f32(self.scale.x);
        writer.write_f32(self.scale.y);
        writer.write_f32(self.scale.z);

        if use_new_format {
            writer.write_i32(self.skin_id);
        }

        if format_version > 6 {
            writer.write_byte(self.state as u8);
        }

        writer.write_byte(self.life);

        if format_version == 8 {
            writer.write_i32(self.map_item_table_id);
            writer.write_i32(self.item_table_sets.len() as i32);
            for set in &self.item_table_sets {
                set.write_doodad(writer, format_version, sub_version, use_new_format);
            }
        }

        writer.write_i32(self.creation_number);
        Ok(())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpecialDoodadData {
    pub type_id: i32,
    pub variation: i32,
    pub position: Point,
}

impl SpecialDoodadData {
    pub fn read(
        reader: &mut Reader,
        _format_version: i32,
        _sub_version: i32,
        _special_doodad_version: i32,
    ) -> Result<Self> {
        Ok(Self {
            type_id: reader.read_i32()?,
            variation: reader.read_i32()?,
            position: Point::new(reader.read_i32()?, reader.read_i32()?),
        })
    }

    pub fn write(
        &self,
        writer: &mut Writer,
        _format_version: i32,
        _sub_version: i32,
        _special_doodad_version: i32,
    ) {
        writer.write_i32(self.type_id);
        writer.write_i32(self.variation);
        writer.write_i32(self.position.x);
        writer.write_i32(self.position.y);
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapDoodads {
    pub format_version: i32,
    pub sub_version: i32,
    pub use_new_format: bool,
    pub doodads: Vec<DoodadData>,
    pub special_doodad_version: i32,
    pub special_doodads: Vec<SpecialDoodadData>,
}

impl MapDoodads {
    pub fn new(format_version: i32, sub_version: i32, use_new_format: bool) -> Self {
        Self {
            format_version,
            sub_version,
            use_new_format,
            ..Default::default()
        }
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let mut reader = Reader::new(bytes);
        Self::read(&mut reader)
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut writer = Writer::new();
        self.write(&mut writer)?;
        Ok(writer.into_bytes())
    }

    pub fn read(reader: &mut Reader) -> Result<Self> {
        if reader.read_i32()? != DOO_SIGNATURE {
            return Err(Error::InvalidData(
                "Expected file header signature at the start of a .doo file.".to_string(),
            ));
        }

        let format_version = reader.read_i32()?;
        let sub_version = reader.read_i32()?;

        let doodad_count = reader.read_i32()?;
        let (doodads, use_new_format) = if doodad_count > 0 {
            let (first, expected_format) = DoodadData::read(reader, format_version, sub_version)?;
            let mut doodads = Vec::with_capacity(doodad_count as usize);
            doodads.push(first);

            for _ in 1..doodad_count {
                let (doodad, actual_format) =
                    DoodadData::read(reader, format_version, sub_version)?;
                if actual_format != expected_format {
                    return Err(Error::InvalidData(
                        "Inconsistent doodad format flag within file.".to_string(),
                    ));
                }
                doodads.push(doodad);
            }

            (doodads, expected_format)
        } else {
            (Vec::new(), false)
        };

        let special_doodad_version = reader.read_i32()?;
        let special_count = reader.read_i32()?;
        let special_doodads = read_counted(special_count, || {
            SpecialDoodadData::read(
                reader,
                format_version,
                sub_version,
                special_doodad_version,
            )
        })?;

        Ok(Self {
            format_version,
            sub_version,
            use_new_format,
            doodads,
            special_doodad_version,
            special_doodads,
        })
    }

    pub fn write(&self, writer: &mut Writer) -> Result<()> {
        writer.write_i32(DOO_SIGNATURE);
        writer.write_i32(self.format_version);
        writer.write_i32(self.sub_version);

        writer.write_i32(self.doodads.len() as i32);
        for doodad in &self.doodads {
            doodad.write(
                writer,
                self.format_version,
                self.sub_version,
                self.use_new_format,
            )?;
        }

        writer.write_i32(self.special_doodad_version);
        writer.write_i32(self.special_doodads.len() as i32);
        for special in &self.special_doodads {
            special.write(
                writer,
                self.format_version,
                self.sub_version,
                self.special_doodad_version,
            );
        }

        Ok(())
    }
}

fn read_counted<T>(count: i32, mut read_one: impl FnMut() -> Result<T>) -> Result<Vec<T>> {
    let count = count.max(0) as usize;
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        values.push(read_one()?);
    }
    Ok(values)
}
