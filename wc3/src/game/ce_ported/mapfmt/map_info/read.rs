use super::super::common::Version;
use super::super::io::{Error, Reader, Result};
use super::super::random_tables::{RandomItemTable, RandomUnitTable};
use super::super::records::{ForceData, PlayerData, TechData, UpgradeData};
use super::super::version::MapInfoFormatVersion;
use super::MapInfo;

impl MapInfo {
    pub fn read(reader: &mut Reader) -> Result<Self> {
        let mut this = Self::default();
        this.read_from(reader)?;
        Ok(this)
    }

    fn read_from(&mut self, reader: &mut Reader) -> Result<()> {
        self.format_version = MapInfoFormatVersion::from(reader.read_i32()?);
        let fv = self.format_version;

        self.read_versioned_header(reader, fv)?;
        self.read_text_metadata(reader)?;
        self.read_legacy_v8_unknowns(reader, fv)?;
        self.read_camera_and_bounds(reader, fv)?;
        self.read_map_flags(reader)?;
        self.read_screen_sections(reader, fv)?;
        self.read_records_and_tables(reader, fv)?;

        Ok(())
    }

    fn read_versioned_header(
        &mut self,
        reader: &mut Reader,
        fv: MapInfoFormatVersion,
    ) -> Result<()> {
        if fv >= MapInfoFormatVersion::V18 {
            self.map_version = reader.read_i32()?;
            self.editor_version = reader.read_i32()?;

            if fv >= MapInfoFormatVersion::V27 {
                self.game_version = Some(Version::new(
                    reader.read_i32()?,
                    reader.read_i32()?,
                    reader.read_i32()?,
                    reader.read_i32()?,
                ));
            }
        }

        Ok(())
    }

    fn read_text_metadata(&mut self, reader: &mut Reader) -> Result<()> {
        self.map_name = Some(reader.read_chars()?);
        self.map_author = Some(reader.read_chars()?);
        self.map_description = Some(reader.read_chars()?);
        self.recommended_players = Some(reader.read_chars()?);
        Ok(())
    }

    fn read_legacy_v8_unknowns(
        &mut self,
        reader: &mut Reader,
        fv: MapInfoFormatVersion,
    ) -> Result<()> {
        if fv == MapInfoFormatVersion::V8 {
            self.unk1 = reader.read_f32()?;
            self.unk2 = reader.read_i32()?;
            self.unk3 = reader.read_f32()?;
            self.unk4 = reader.read_f32()?;
            self.unk5 = reader.read_f32()?;
            self.unk6 = reader.read_i32()?;
        }

        Ok(())
    }

    fn read_camera_and_bounds(
        &mut self,
        reader: &mut Reader,
        fv: MapInfoFormatVersion,
    ) -> Result<()> {
        let mut camera_bounds = [0.0f32; 8];
        for item in &mut camera_bounds {
            *item = reader.read_f32()?;
        }

        if fv >= MapInfoFormatVersion::V15 {
            let mut complements = [0i32; 4];
            for item in &mut complements {
                *item = reader.read_i32()?;
            }
            self.camera_bounds_complements = Some(complements);
        }

        self.camera_bounds = Some(camera_bounds);

        self.playable_map_area_width = reader.read_i32()?;
        self.playable_map_area_height = reader.read_i32()?;

        if fv == MapInfoFormatVersion::V8 {
            self.unk7 = reader.read_i32()?;
        }

        Ok(())
    }

    fn read_map_flags(&mut self, reader: &mut Reader) -> Result<()> {
        self.map_flags = reader.read_i32()?;
        self.tileset = reader.read_char()?;
        Ok(())
    }

    fn read_screen_sections(
        &mut self,
        reader: &mut Reader,
        fv: MapInfoFormatVersion,
    ) -> Result<()> {
        if fv >= MapInfoFormatVersion::V23 {
            self.loading_screen_background_number = reader.read_i32()?;
            self.loading_screen_path = Some(reader.read_chars()?);
        } else if fv >= MapInfoFormatVersion::V18 {
            self.campaign_background_number = reader.read_i32()?;
        } else if fv >= MapInfoFormatVersion::V15 {
            self.loading_screen_path = Some(reader.read_chars()?);
        }

        if fv < MapInfoFormatVersion::V10 {
            return Ok(());
        }

        self.loading_screen_text = Some(reader.read_chars()?);
        self.loading_screen_title = Some(reader.read_chars()?);

        if fv >= MapInfoFormatVersion::V15 {
            self.loading_screen_subtitle = Some(reader.read_chars()?);
        }

        if fv >= MapInfoFormatVersion::V23 {
            self.game_data_set = reader.read_i32()?;
            self.prologue_screen_path = Some(reader.read_chars()?);
        } else if fv >= MapInfoFormatVersion::V18 {
            self.loading_screen_number = reader.read_i32()?;
        } else if fv >= MapInfoFormatVersion::V15 {
            self.prologue_screen_path = Some(reader.read_chars()?);
        }

        if fv >= MapInfoFormatVersion::V11 {
            self.prologue_screen_text = Some(reader.read_chars()?);
            self.prologue_screen_title = Some(reader.read_chars()?);

            if fv >= MapInfoFormatVersion::V15 {
                self.prologue_screen_subtitle = Some(reader.read_chars()?);
            }
        }

        if fv >= MapInfoFormatVersion::V23 {
            self.fog_style = reader.read_i32()?;
            self.fog_start_z = reader.read_f32()?;
            self.fog_end_z = reader.read_f32()?;
            self.fog_density = reader.read_f32()?;
            self.fog_color = reader.read_color_bgra()?;

            if fv >= MapInfoFormatVersion::V25 {
                self.global_weather = reader.read_i32()?;
            }

            self.sound_environment = Some(reader.read_chars()?);
            self.light_environment = reader.read_char()?;
            self.water_tinting_color = reader.read_color_bgra()?;
        }

        if fv >= MapInfoFormatVersion::V28 {
            self.script_language = reader.read_i32()?;
        }

        if fv >= MapInfoFormatVersion::V31 {
            self.supported_modes = reader.read_i32()?;
            self.game_data_version = reader.read_i32()?;
        }

        Ok(())
    }

    fn read_records_and_tables(
        &mut self,
        reader: &mut Reader,
        fv: MapInfoFormatVersion,
    ) -> Result<()> {
        self.players = read_counted_i32(reader, |reader| PlayerData::read(reader, fv))?;
        self.forces = read_counted_i32(reader, |reader| ForceData::read(reader, fv))?;

        if reader.read_byte()? == u8::MAX {
            self.skip_data = true;
            return Ok(());
        }

        reader.seek_relative(-1);

        self.upgrade_data = read_counted_i32(reader, |reader| UpgradeData::read(reader, fv))?;

        if reader.position() == reader.len() {
            return Ok(());
        }

        self.tech_data = read_counted_i32(reader, |reader| TechData::read(reader, fv))?;

        if fv >= MapInfoFormatVersion::V15 {
            self.random_unit_tables =
                Some(read_counted_i32(reader, |reader| RandomUnitTable::read(reader, fv))?);
        }

        if fv >= MapInfoFormatVersion::V24 {
            self.random_item_tables =
                Some(read_counted_i32(reader, |reader| RandomItemTable::read(reader, fv))?);
        }

        if fv >= MapInfoFormatVersion::V26
            && fv < MapInfoFormatVersion::V28
            && reader.read_i32()? != 0
        {
            return Err(Error::InvalidData(
                "Expected trailing zero for v26/v27 map info.".to_string(),
            ));
        }

        Ok(())
    }
}

fn read_counted_i32<T>(
    reader: &mut Reader,
    mut read_one: impl FnMut(&mut Reader) -> Result<T>,
) -> Result<Vec<T>> {
    let count = reader.read_i32()?.max(0) as usize;
    let mut values = Vec::with_capacity(count);
    for _ in 0..count {
        values.push(read_one(reader)?);
    }
    Ok(values)
}
