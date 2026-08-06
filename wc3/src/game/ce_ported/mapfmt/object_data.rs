
use super::io::{Error, Reader, Result, Writer};
use super::version::ObjectDataFormatVersion;

const MAX_EXTENSION_LEN: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjectDataKind {
    Unit,
    Item,
    Destructable,
    Doodad,
    Ability,
    Buff,
    Upgrade,
}

impl ObjectDataKind {
    pub fn from_extension(extension: &[u8]) -> Option<Self> {
        let name = extension.strip_prefix(b".").unwrap_or(extension);
        if name.len() > MAX_EXTENSION_LEN {
            return None;
        }

        match name.to_ascii_lowercase().as_slice() {
            b"w3u" => Some(Self::Unit),
            b"w3t" => Some(Self::Item),
            b"w3b" => Some(Self::Destructable),
            b"w3d" => Some(Self::Doodad),
            b"w3a" => Some(Self::Ability),
            b"w3h" => Some(Self::Buff),
            b"w3q" => Some(Self::Upgrade),
            _ => None,
        }
    }

    pub fn has_levels(self) -> bool {
        matches!(self, Self::Doodad | Self::Ability | Self::Upgrade)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModificationValue {
    Int(i32),
    Real(f32),
    Unreal(f32),
    Text(Vec<u8>),
}

impl ModificationValue {
    pub fn variation_type(&self) -> i32 {
        match self {
            Self::Int(_) => 0,
            Self::Real(_) => 1,
            Self::Unreal(_) => 2,
            Self::Text(_) => 3,
        }
    }

    fn read_from(reader: &mut Reader, variation_type: i32) -> Result<Self> {
        match variation_type {
            0 => Ok(Self::Int(reader.read_i32()?)),
            1 => Ok(Self::Real(reader.read_f32()?)),
            2 => Ok(Self::Unreal(reader.read_f32()?)),
            3 => Ok(Self::Text(reader.read_cstr_bytes()?.to_vec())),
            other => Err(Error::InvalidData(format!(
                "Unknown modification variation type {other}."
            ))),
        }
    }

    fn write_to(&self, writer: &mut Writer) {
        match self {
            Self::Int(value) => writer.write_i32(*value),
            Self::Real(value) | Self::Unreal(value) => writer.write_f32(*value),
            Self::Text(value) => {
                writer.write_bytes(value);
                writer.write_u8(0);
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Modification {
    pub id: u32,
    pub value: ModificationValue,
    pub level: i32,
    pub data_pointer: i32,
    pub end_marker: u32,
}

impl Modification {
    fn read_from(reader: &mut Reader, kind: ObjectDataKind) -> Result<Self> {
        let id = reader.read_u32()?;
        let variation_type = reader.read_i32()?;

        let (level, data_pointer) = if kind.has_levels() {
            (reader.read_i32()?, reader.read_i32()?)
        } else {
            (0, 0)
        };

        let value = ModificationValue::read_from(reader, variation_type)?;
        let end_marker = reader.read_u32()?;

        Ok(Self {
            id,
            value,
            level,
            data_pointer,
            end_marker,
        })
    }

    fn write_to(&self, writer: &mut Writer, kind: ObjectDataKind) {
        writer.write_u32(self.id);
        writer.write_i32(self.value.variation_type());

        if kind.has_levels() {
            writer.write_i32(self.level);
            writer.write_i32(self.data_pointer);
        }

        self.value.write_to(writer);
        writer.write_u32(self.end_marker);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectModifications {
    pub base_id: u32,
    pub new_id: u32,
    pub variations: i32,
    pub variation_data: i32,
    pub modifications: Vec<Modification>,
}

impl ObjectModifications {
    fn read_from(
        reader: &mut Reader,
        format_version: ObjectDataFormatVersion,
        kind: ObjectDataKind,
    ) -> Result<Self> {
        let base_id = reader.read_u32()?;
        let new_id = reader.read_u32()?;

        let (variations, variation_data) = if format_version >= ObjectDataFormatVersion::V3 {
            (reader.read_i32()?, reader.read_i32()?)
        } else {
            (1, 0)
        };

        let count = reader.read_i32()?;
        if count < 0 {
            return Err(Error::InvalidData(format!(
                "Object '{}' declares a negative modification count of {count}.",
                fourcc(new_id)
            )));
        }

        let mut modifications = Vec::new();
        for _ in 0..count {
            modifications.push(Modification::read_from(reader, kind)?);
        }

        Ok(Self {
            base_id,
            new_id,
            variations,
            variation_data,
            modifications,
        })
    }

    fn write_to(
        &self,
        writer: &mut Writer,
        format_version: ObjectDataFormatVersion,
        kind: ObjectDataKind,
    ) -> Result<()> {
        writer.write_u32(self.base_id);
        writer.write_u32(self.new_id);

        if format_version >= ObjectDataFormatVersion::V3 {
            writer.write_i32(self.variations);
            writer.write_i32(self.variation_data);
        } else if self.variations != 1 {
            return Err(Error::InvalidOperation(format!(
                "Object '{}' has {} variation sets, which {format_version} cannot represent.",
                fourcc(self.new_id),
                self.variations
            )));
        }

        writer.write_i32(self.modifications.len() as i32);

        for modification in &self.modifications {
            modification.write_to(writer, kind);
        }

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectData {
    pub format_version: ObjectDataFormatVersion,
    pub kind: ObjectDataKind,
    pub original_objects: Vec<ObjectModifications>,
    pub custom_objects: Vec<ObjectModifications>,
}

impl ObjectData {
    pub fn from_bytes(bytes: &[u8], kind: ObjectDataKind) -> Result<Self> {
        let mut reader = Reader::new(bytes);
        let data = Self::read_from(&mut reader, kind)?;

        if !reader.at_end() {
            return Err(Error::InvalidData(format!(
                "{} unread bytes remain after the object tables.",
                reader.len() - reader.position()
            )));
        }

        Ok(data)
    }

    pub fn read_from(reader: &mut Reader, kind: ObjectDataKind) -> Result<Self> {
        let format_version = ObjectDataFormatVersion::from(reader.read_i32()?);

        Ok(Self {
            format_version,
            kind,
            original_objects: read_table(reader, format_version, kind)?,
            custom_objects: read_table(reader, format_version, kind)?,
        })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut writer = Writer::new();
        self.write_to(&mut writer)?;
        Ok(writer.into_bytes())
    }

    pub fn write_to(&self, writer: &mut Writer) -> Result<()> {
        writer.write_i32(self.format_version.value());
        write_table(writer, &self.original_objects, self.format_version, self.kind)?;
        write_table(writer, &self.custom_objects, self.format_version, self.kind)
    }
}

fn read_table(
    reader: &mut Reader,
    format_version: ObjectDataFormatVersion,
    kind: ObjectDataKind,
) -> Result<Vec<ObjectModifications>> {
    let count = reader.read_i32()?;
    if count < 0 {
        return Err(Error::InvalidData(format!(
            "Object table declares a negative object count of {count}."
        )));
    }

    let mut objects = Vec::new();
    for _ in 0..count {
        objects.push(ObjectModifications::read_from(reader, format_version, kind)?);
    }

    Ok(objects)
}

fn write_table(
    writer: &mut Writer,
    objects: &[ObjectModifications],
    format_version: ObjectDataFormatVersion,
    kind: ObjectDataKind,
) -> Result<()> {
    writer.write_i32(objects.len() as i32);

    for object in objects {
        object.write_to(writer, format_version, kind)?;
    }

    Ok(())
}

fn fourcc(id: u32) -> String {
    String::from_utf8_lossy(&id.to_le_bytes()).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(base: &[u8; 4], new: &[u8; 4], value: ModificationValue) -> ObjectModifications {
        ObjectModifications {
            base_id: u32::from_le_bytes(*base),
            new_id: u32::from_le_bytes(*new),
            variations: 1,
            variation_data: 0,
            modifications: vec![Modification {
                id: u32::from_le_bytes(*b"unam"),
                value,
                level: 0,
                data_pointer: 0,
                end_marker: 0,
            }],
        }
    }

    fn sample(kind: ObjectDataKind, value: ModificationValue) -> ObjectData {
        ObjectData {
            format_version: ObjectDataFormatVersion::V3,
            kind,
            original_objects: vec![object(b"hfoo", b"hfoo", value.clone())],
            custom_objects: vec![object(b"hfoo", b"x000", value)],
        }
    }

    fn downgrade(mut data: ObjectData) -> Result<Vec<u8>> {
        data.format_version = ObjectDataFormatVersion::V2;
        data.to_bytes()
    }

    #[test]
    fn kind_is_resolved_from_extension_either_way() {
        assert_eq!(
            ObjectDataKind::from_extension(b".w3u"),
            Some(ObjectDataKind::Unit)
        );
        assert_eq!(
            ObjectDataKind::from_extension(b"W3A"),
            Some(ObjectDataKind::Ability)
        );
        assert_eq!(ObjectDataKind::from_extension(b".w3e"), None);
    }

    #[test]
    fn only_doodads_abilities_and_upgrades_carry_levels() {
        assert!(ObjectDataKind::Ability.has_levels());
        assert!(ObjectDataKind::Doodad.has_levels());
        assert!(ObjectDataKind::Upgrade.has_levels());
        assert!(!ObjectDataKind::Unit.has_levels());
        assert!(!ObjectDataKind::Item.has_levels());
        assert!(!ObjectDataKind::Buff.has_levels());
        assert!(!ObjectDataKind::Destructable.has_levels());
    }

    #[test]
    fn round_trip_preserves_every_field() {
        for kind in [ObjectDataKind::Unit, ObjectDataKind::Ability] {
            let data = sample(kind, ModificationValue::Int(7));
            let bytes = data.to_bytes().unwrap();
            assert_eq!(ObjectData::from_bytes(&bytes, kind).unwrap(), data);
        }
    }

    #[test]
    fn downgrade_removes_eight_bytes_per_object() {
        for kind in [ObjectDataKind::Unit, ObjectDataKind::Ability] {
            let data = sample(kind, ModificationValue::Real(1.5));
            let objects = data.original_objects.len() + data.custom_objects.len();

            let original = data.to_bytes().unwrap();
            let downgraded = downgrade(data).unwrap();

            assert_eq!(original.len() - downgraded.len(), 8 * objects);
        }
    }

    #[test]
    fn downgraded_output_reparses_as_the_older_version() {
        let kind = ObjectDataKind::Upgrade;
        let downgraded = downgrade(sample(kind, ModificationValue::Unreal(0.25))).unwrap();
        let reparsed = ObjectData::from_bytes(&downgraded, kind).unwrap();

        assert_eq!(reparsed.format_version, ObjectDataFormatVersion::V2);
        assert_eq!(reparsed.custom_objects.len(), 1);
    }

    #[test]
    fn text_values_survive_bytes_that_are_not_utf8() {
        let kind = ObjectDataKind::Unit;
        let text = vec![0x41, 0xE9, 0xFF, 0x42];
        let data = sample(kind, ModificationValue::Text(text.clone()));

        let downgraded = downgrade(data).unwrap();
        let reparsed = ObjectData::from_bytes(&downgraded, kind).unwrap();

        assert_eq!(
            reparsed.custom_objects[0].modifications[0].value,
            ModificationValue::Text(text)
        );
    }

    #[test]
    fn multiple_variation_sets_cannot_be_downgraded() {
        let mut data = sample(ObjectDataKind::Unit, ModificationValue::Int(1));
        data.custom_objects[0].variations = 2;

        assert!(matches!(
            downgrade(data),
            Err(Error::InvalidOperation(_))
        ));
    }

    #[test]
    fn trailing_bytes_are_rejected() {
        let mut bytes = sample(ObjectDataKind::Unit, ModificationValue::Int(1))
            .to_bytes()
            .unwrap();
        bytes.push(0);

        assert!(ObjectData::from_bytes(&bytes, ObjectDataKind::Unit).is_err());
    }
}
