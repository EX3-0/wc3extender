#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AttackType(pub u32);

impl AttackType {
    pub const NONE: Self = Self(0);
    pub const NORMAL: Self = Self(1);
    pub const PIERCING: Self = Self(2);
    pub const SIEGE: Self = Self(3);
    pub const MAGIC: Self = Self(4);
    pub const CHAOS: Self = Self(5);
    pub const HERO: Self = Self(6);
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DamageType(pub u32);

impl DamageType {
    pub const UNKNOWN: Self = Self(1 << 0);
    pub const DAMAGE_TYPE_1: Self = Self(1 << 1);
    pub const DAMAGE_TYPE_2: Self = Self(1 << 2);
    pub const DAMAGE_TYPE_3: Self = Self(1 << 3);
    pub const NORMAL: Self = Self(1 << 4);
    pub const ENHANCED: Self = Self(1 << 5);
    pub const FIRE: Self = Self(1 << 8);
    pub const COLD: Self = Self(1 << 9);
    pub const LIGHTNING: Self = Self(1 << 10);
    pub const POISON: Self = Self(1 << 11);
    pub const DISEASE: Self = Self(1 << 12);
    pub const DIVINE: Self = Self(1 << 13);
    pub const MAGIC: Self = Self(1 << 14);
    pub const SONIC: Self = Self(1 << 15);
    pub const ACID: Self = Self(1 << 16);
    pub const FORCE: Self = Self(1 << 17);
    pub const DEATH: Self = Self(1 << 18);
    pub const MIND: Self = Self(1 << 19);
    pub const PLANT: Self = Self(1 << 20);
    pub const DEFENSIVE: Self = Self(1 << 21);
    pub const DEMOLITION: Self = Self(1 << 22);
    pub const SLOW_POISON: Self = Self(1 << 23);
    pub const SPIRIT_LINK: Self = Self(1 << 24);
    pub const SHADOW_STRIKE: Self = Self(1 << 25);
    pub const UNIVERSAL: Self = Self(1 << 26);
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DamageTypeIndex(pub u32);

impl DamageTypeIndex {
    pub const UNKNOWN: Self = Self(0);
    pub const DAMAGE_TYPE_1: Self = Self(1);
    pub const DAMAGE_TYPE_2: Self = Self(2);
    pub const DAMAGE_TYPE_3: Self = Self(3);
    pub const NORMAL: Self = Self(4);
    pub const ENHANCED: Self = Self(5);
    pub const FIRE: Self = Self(8);
    pub const COLD: Self = Self(9);
    pub const LIGHTNING: Self = Self(10);
    pub const POISON: Self = Self(11);
    pub const DISEASE: Self = Self(12);
    pub const DIVINE: Self = Self(13);
    pub const MAGIC: Self = Self(14);
    pub const SONIC: Self = Self(15);
    pub const ACID: Self = Self(16);
    pub const FORCE: Self = Self(17);
    pub const DEATH: Self = Self(18);
    pub const MIND: Self = Self(19);
    pub const PLANT: Self = Self(20);
    pub const DEFENSIVE: Self = Self(21);
    pub const DEMOLITION: Self = Self(22);
    pub const SLOW_POISON: Self = Self(23);
    pub const SPIRIT_LINK: Self = Self(24);
    pub const SHADOW_STRIKE: Self = Self(25);
    pub const UNIVERSAL: Self = Self(26);
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AttackFlags(pub u32);

impl AttackFlags {
    pub const NONE: Self = Self(0);
    pub const RANGED: Self = Self(1);
    pub const ATTACK: Self = Self(0x100);

    #[inline]
    pub const fn contains(self, flag: Self) -> bool {
        self.0 & flag.0 == flag.0
    }
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WeaponSound(pub u32);

impl WeaponSound {
    pub const UNKNOWN: Self = Self(0);
    pub const METAL_LIGHT_CHOP: Self = Self(1);
    pub const METAL_MEDIUM_CHOP: Self = Self(2);
    pub const METAL_HEAVY_CHOP: Self = Self(3);
    pub const METAL_LIGHT_SLICE: Self = Self(4);
    pub const METAL_MEDIUM_SLICE: Self = Self(5);
    pub const METAL_HEAVY_SLICE: Self = Self(6);
    pub const METAL_MEDIUM_BASH: Self = Self(7);
    pub const METAL_HEAVY_BASH: Self = Self(8);
    pub const METAL_MEDIUM_STAB: Self = Self(9);
    pub const METAL_HEAVY_STAB: Self = Self(10);
    pub const WOOD_LIGHT_SLICE: Self = Self(11);
    pub const WOOD_MEDIUM_SLICE: Self = Self(12);
    pub const WOOD_HEAVY_SLICE: Self = Self(13);
    pub const WOOD_LIGHT_BASH: Self = Self(14);
    pub const WOOD_MEDIUM_BASH: Self = Self(15);
    pub const WOOD_HEAVY_BASH: Self = Self(16);
    pub const WOOD_LIGHT_STAB: Self = Self(17);
    pub const WOOD_MEDIUM_STAB: Self = Self(18);
    pub const CLAW_LIGHT_SLICE: Self = Self(19);
    pub const CLAW_MEDIUM_SLICE: Self = Self(20);
    pub const CLAW_HEAVY_SLICE: Self = Self(21);
    pub const AXE_MEDIUM_CHOP: Self = Self(22);
    pub const ROCK_HEAVY_BASH: Self = Self(23);
}

#[repr(transparent)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnitFlags1(pub u32);

impl UnitFlags1 {
    pub const INVULNERABLE: Self = Self(0x100);

    #[inline]
    pub const fn contains(self, flag: Self) -> bool {
        self.0 & flag.0 == flag.0
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DamageData {
    pub source: usize,
    pub weapon_sound: WeaponSound,
    pub field_08: i32,
    pub attack_flags: AttackFlags,
    pub amount: f32,
    pub damage_types: DamageType,
    pub field_18: f32,
    pub field_1c: i32,
    pub attack_type: AttackType,
}

#[cfg(target_pointer_width = "32")]
const _: [(); 0x24] = [(); core::mem::size_of::<DamageData>()];
