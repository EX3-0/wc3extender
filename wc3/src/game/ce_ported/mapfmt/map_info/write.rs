use super::super::common::Color;
use super::super::io::{Error, Result, Writer};
use super::super::version::MapInfoFormatVersion;
use super::MapInfo;

impl MapInfo {
    pub fn write(&self, writer: &mut Writer) -> Result<()> {
        let fv = self.format_version;

        writer.write_i32(fv.value());
        self.write_versioned_header(writer, fv)?;
        self.write_text_metadata(writer)?;
        self.write_legacy_v8_unknowns(writer, fv);
        self.write_camera_and_bounds(writer, fv)?;
        self.write_map_flags(writer);
        self.write_screen_sections(writer, fv)?;
        self.write_records_and_tables(writer, fv)?;

        Ok(())
    }

    fn write_versioned_header(
        &self,
        writer: &mut Writer,
        fv: MapInfoFormatVersion,
    ) -> Result<()> {
        if fv >= MapInfoFormatVersion::V18 {
            writer.write_i32(self.map_version);
            writer.write_i32(self.editor_version);

            if fv >= MapInfoFormatVersion::V27 {
                let game_version = self.game_version.ok_or_else(|| {
                    Error::InvalidOperation(
                        "Cannot serialize MapInfo, because GameVersion is null.".to_string(),
                    )
                })?;

                writer.write_i32(game_version.major);
                writer.write_i32(game_version.minor);
                writer.write_i32(game_version.build);
                writer.write_i32(game_version.revision);
            }
        }

        Ok(())
    }

    fn write_text_metadata(&self, writer: &mut Writer) -> Result<()> {
        write_optional_cstring(writer, &self.map_name)?;
        write_optional_cstring(writer, &self.map_author)?;
        write_optional_cstring(writer, &self.map_description)?;
        write_optional_cstring(writer, &self.recommended_players)?;
        Ok(())
    }

    fn write_legacy_v8_unknowns(&self, writer: &mut Writer, fv: MapInfoFormatVersion) {
        if fv == MapInfoFormatVersion::V8 {
            writer.write_f32(self.unk1);
            writer.write_i32(self.unk2);
            writer.write_f32(self.unk3);
            writer.write_f32(self.unk4);
            writer.write_f32(self.unk5);
            writer.write_i32(self.unk6);
        }
    }

    fn write_camera_and_bounds(
        &self,
        writer: &mut Writer,
        fv: MapInfoFormatVersion,
    ) -> Result<()> {
        let camera_bounds = self.camera_bounds.ok_or_else(|| {
            Error::InvalidOperation(
                "Cannot serialize MapInfo, because CameraBounds is null.".to_string(),
            )
        })?;

        for value in camera_bounds {
            writer.write_f32(value);
        }

        if fv >= MapInfoFormatVersion::V15 {
            let complements = self.camera_bounds_complements.ok_or_else(|| {
                Error::InvalidOperation(
                    "Cannot serialize MapInfo, because CameraBoundsComplements is null."
                        .to_string(),
                )
            })?;

            for value in complements {
                writer.write_i32(value);
            }
        }

        writer.write_i32(self.playable_map_area_width);
        writer.write_i32(self.playable_map_area_height);

        if fv == MapInfoFormatVersion::V8 {
            writer.write_i32(self.unk7);
        }

        Ok(())
    }

    fn write_map_flags(&self, writer: &mut Writer) {
        writer.write_i32(self.map_flags);
        writer.write_char(self.tileset);
    }

    fn write_screen_sections(
        &self,
        writer: &mut Writer,
        fv: MapInfoFormatVersion,
    ) -> Result<()> {
        if fv >= MapInfoFormatVersion::V23 {
            writer.write_i32(self.loading_screen_background_number);
            write_optional_cstring(writer, &self.loading_screen_path)?;
        } else if fv >= MapInfoFormatVersion::V18 {
            writer.write_i32(self.campaign_background_number);
        } else if fv >= MapInfoFormatVersion::V15 {
            write_optional_cstring(writer, &self.loading_screen_path)?;
        }

        if fv < MapInfoFormatVersion::V10 {
            return Ok(());
        }

        write_optional_cstring(writer, &self.loading_screen_text)?;
        write_optional_cstring(writer, &self.loading_screen_title)?;

        if fv >= MapInfoFormatVersion::V15 {
            write_optional_cstring(writer, &self.loading_screen_subtitle)?;
        }

        if fv >= MapInfoFormatVersion::V23 {
            writer.write_i32(self.game_data_set);
            write_optional_cstring(writer, &self.prologue_screen_path)?;
        } else if fv >= MapInfoFormatVersion::V18 {
            writer.write_i32(self.loading_screen_number);
        } else if fv >= MapInfoFormatVersion::V15 {
            write_optional_cstring(writer, &self.prologue_screen_path)?;
        }

        if fv >= MapInfoFormatVersion::V11 {
            write_optional_cstring(writer, &self.prologue_screen_text)?;
            write_optional_cstring(writer, &self.prologue_screen_title)?;

            if fv >= MapInfoFormatVersion::V15 {
                write_optional_cstring(writer, &self.prologue_screen_subtitle)?;
            }
        }

        if fv >= MapInfoFormatVersion::V23 {
            writer.write_i32(self.fog_style);
            writer.write_f32(self.fog_start_z);
            writer.write_f32(self.fog_end_z);
            writer.write_f32(self.fog_density);
            writer.write_i32(color_as_argb_i32(self.fog_color));

            if fv >= MapInfoFormatVersion::V25 {
                writer.write_i32(self.global_weather);
            }

            write_optional_cstring(writer, &self.sound_environment)?;
            writer.write_char(self.light_environment);
            writer.write_i32(color_as_argb_i32(self.water_tinting_color));
        }

        if fv >= MapInfoFormatVersion::V28 {
            writer.write_i32(self.script_language);
        }

        if fv >= MapInfoFormatVersion::V31 {
            writer.write_i32(self.supported_modes);
            writer.write_i32(self.game_data_version);
        }

        Ok(())
    }

    fn write_records_and_tables(
        &self,
        writer: &mut Writer,
        fv: MapInfoFormatVersion,
    ) -> Result<()> {
        writer.write_i32(self.players.len() as i32);
        for player in &self.players {
            player.write(writer, fv)?;
        }

        writer.write_i32(self.forces.len() as i32);
        for force in &self.forces {
            force.write(writer, fv)?;
        }

        if self.skip_data {
            writer.write_byte(u8::MAX);
            return Ok(());
        }

        writer.write_i32(self.upgrade_data.len() as i32);
        for upgrade in &self.upgrade_data {
            upgrade.write(writer, fv);
        }

        writer.write_i32(self.tech_data.len() as i32);
        for tech in &self.tech_data {
            tech.write(writer, fv);
        }

        if fv >= MapInfoFormatVersion::V15 {
            let tables = self.random_unit_tables.as_ref().ok_or_else(|| {
                Error::InvalidOperation(
                    "Cannot serialize MapInfo, because RandomUnitTables is null.".to_string(),
                )
            })?;

            writer.write_i32(tables.len() as i32);
            for table in tables {
                table.write(writer, fv)?;
            }
        }

        if fv >= MapInfoFormatVersion::V24 {
            let tables = self.random_item_tables.as_ref().ok_or_else(|| {
                Error::InvalidOperation(
                    "Cannot serialize MapInfo, because RandomItemTables is null.".to_string(),
                )
            })?;

            writer.write_i32(tables.len() as i32);
            for table in tables {
                table.write(writer, fv)?;
            }
        }

        if fv >= MapInfoFormatVersion::V26 && fv < MapInfoFormatVersion::V28 {
            writer.write_i32(0);
        }

        Ok(())
    }
}

fn write_optional_cstring(writer: &mut Writer, value: &Option<String>) -> Result<()> {
    writer.write_cstring(value.as_deref())
}

fn color_as_argb_i32(color: Color) -> i32 {
    let packed = ((color.a as u32) << 24)
        | ((color.r as u32) << 16)
        | ((color.g as u32) << 8)
        | (color.b as u32);

    packed as i32
}
