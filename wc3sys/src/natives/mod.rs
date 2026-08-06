pub mod frames;

pub mod conversions;

pub mod math;

pub mod buffs;

pub mod spells;

pub mod damage;
pub mod sync;

pub fn init() -> crate::error::Result<()> {
    frames::init()?;
    conversions::register_custom_natives();
    math::register_custom_natives();
    buffs::init();
    spells::init();
    damage::init()?;
    sync::init()?;
    Ok(())
}
