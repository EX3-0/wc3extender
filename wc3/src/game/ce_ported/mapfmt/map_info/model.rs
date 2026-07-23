use super::super::common::{Color, Version};
use super::super::io::{Reader, Result, Writer};
use super::super::random_tables::{RandomItemTable, RandomUnitTable};
use super::super::records::{ForceData, PlayerData, TechData, UpgradeData};
use super::super::version::MapInfoFormatVersion;

#[derive(Debug, Clone, PartialEq)]
pub struct MapInfo {
    pub(super) skip_data: bool,

    pub format_version: MapInfoFormatVersion,
    pub map_version: i32,
    pub editor_version: i32,
    pub game_version: Option<Version>,

    pub map_name: Option<String>,
    pub map_author: Option<String>,
    pub map_description: Option<String>,
    pub recommended_players: Option<String>,

    pub unk1: f32,
    pub unk2: i32,
    pub unk3: f32,
    pub unk4: f32,
    pub unk5: f32,
    pub unk6: i32,

    pub camera_bounds: Option<[f32; 8]>,
    pub camera_bounds_complements: Option<[i32; 4]>,
    pub playable_map_area_width: i32,
    pub playable_map_area_height: i32,
    pub unk7: i32,

    pub map_flags: i32,
    pub tileset: char,

    pub campaign_background_number: i32,
    pub loading_screen_background_number: i32,
    pub loading_screen_path: Option<String>,
    pub loading_screen_text: Option<String>,
    pub loading_screen_title: Option<String>,
    pub loading_screen_subtitle: Option<String>,
    pub loading_screen_number: i32,
    pub game_data_set: i32,

    pub prologue_screen_path: Option<String>,
    pub prologue_screen_text: Option<String>,
    pub prologue_screen_title: Option<String>,
    pub prologue_screen_subtitle: Option<String>,

    pub fog_style: i32,
    pub fog_start_z: f32,
    pub fog_end_z: f32,
    pub fog_density: f32,
    pub fog_color: Color,
    pub global_weather: i32,
    pub sound_environment: Option<String>,
    pub light_environment: char,
    pub water_tinting_color: Color,

    pub script_language: i32,
    pub supported_modes: i32,
    pub game_data_version: i32,

    pub players: Vec<PlayerData>,
    pub forces: Vec<ForceData>,
    pub upgrade_data: Vec<UpgradeData>,
    pub tech_data: Vec<TechData>,
    pub random_unit_tables: Option<Vec<RandomUnitTable>>,
    pub random_item_tables: Option<Vec<RandomItemTable>>,
}

impl Default for MapInfo {
    fn default() -> Self {
        Self {
            skip_data: false,
            format_version: MapInfoFormatVersion::from(0),
            map_version: 0,
            editor_version: 0,
            game_version: None,

            map_name: None,
            map_author: None,
            map_description: None,
            recommended_players: None,

            unk1: 0.0,
            unk2: 0,
            unk3: 0.0,
            unk4: 0.0,
            unk5: 0.0,
            unk6: 0,

            camera_bounds: None,
            camera_bounds_complements: None,
            playable_map_area_width: 0,
            playable_map_area_height: 0,
            unk7: 0,

            map_flags: 0,
            tileset: '\0',

            campaign_background_number: 0,
            loading_screen_background_number: 0,
            loading_screen_path: None,
            loading_screen_text: None,
            loading_screen_title: None,
            loading_screen_subtitle: None,
            loading_screen_number: 0,
            game_data_set: 0,

            prologue_screen_path: None,
            prologue_screen_text: None,
            prologue_screen_title: None,
            prologue_screen_subtitle: None,

            fog_style: 0,
            fog_start_z: 0.0,
            fog_end_z: 0.0,
            fog_density: 0.0,
            fog_color: Color::default(),
            global_weather: 0,
            sound_environment: None,
            light_environment: '\0',
            water_tinting_color: Color::default(),

            script_language: 0,
            supported_modes: 0,
            game_data_version: 0,

            players: Vec::new(),
            forces: Vec::new(),
            upgrade_data: Vec::new(),
            tech_data: Vec::new(),
            random_unit_tables: Some(Vec::new()),
            random_item_tables: Some(Vec::new()),
        }
    }
}

impl MapInfo {
    pub fn new(format_version: MapInfoFormatVersion) -> Self {
        Self {
            format_version,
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
}
