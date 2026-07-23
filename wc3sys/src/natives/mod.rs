pub mod frames;

pub mod conversions;

pub mod math;

pub mod buffs;

pub mod ce_ported;

pub mod spells;

pub fn init() -> crate::error::Result<()> {
    frames::init()?;
    conversions::register_custom_natives();
    math::register_custom_natives();
    ce_ported::register_custom_natives();
    buffs::init();
    spells::init();
    Ok(())
}
