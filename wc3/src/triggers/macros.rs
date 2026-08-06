//! `custom_trigger!` â€” declarative macro producing a struct and its
//! [`EngineOverride`] impl.
//!
//! # Syntax
//!
//! ```ignore
//! wc3::custom_trigger! {
//!     DamageEventTrigger {
//!         // Blizzard getter override (ident RHS):
//!         trigger: u32 => triggering_trigger,
//!         player:  u32 => triggering_player,
//!
//!         // Custom getter (string literal RHS):
//!         exploded_unit: u32 => "GetExplodedUnit",
//!     }
//! }
//! ```

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

/// Distinguish between literal (string) and ident (method name) RHS for
/// the customâ€‘getter path. `$target:literal` matches e.g. `"GetExplodedUnit"`;
/// `$target:ident` matches `triggering_player` etc.
///
/// For literals: emit `if name == literal { return Some(ptr) }`.
/// For idents:  emit nothing (these are handled by the vtable, not custom).
#[doc(hidden)]
#[macro_export]
macro_rules! custom_trigger_custom_field {
    ($self:ident, $field:ident, $target:literal, $ty:ty) => {
        if name == $target {
            return ::core::option::Option::Some(
                &$self.$field as *const _ as *const ::core::ffi::c_void,
            );
        }
    };
    ($self:ident, $field:ident, $target:ident, $ty:ty) => {
        // Blizzard getter â€” no custom lookup needed.
    };
}

// ---------------------------------------------------------------------------
// Public entry point
// ---------------------------------------------------------------------------

#[macro_export]
macro_rules! custom_trigger {
    (
        $(#[$outer:meta])*
        $name:ident {
            $(
                $(#[$field_meta:meta])*
                $field:ident : $ty:ty => $target:tt
            ),* $(,)?
        }
    ) => {
        $(#[$outer])*
        pub struct $name {
            $(
                $(#[$field_meta])*
                pub $field: $ty,
            )*
        }

        impl $crate::triggers::EngineOverride for $name {
            // ---- Blizzard getter methods (vtable) ----
            // Expand only the fields that have an ident target.
            $crate::custom_trigger_blizzard_fields! { $($field : $ty => $target),* }

            // ---- Custom getter lookup (string match) ----
            fn get_custom(&self, name: &'static str) -> ::core::option::Option<*const ::core::ffi::c_void> {
                $(
                    $crate::custom_trigger_custom_field!(self, $field, $target, $ty);
                )*
                ::core::option::Option::None
            }
        }
    };
}

/// Emits a `fn method(&self) -> Option<Ty>` for each field with an ident target.
/// Fields with a literal target are silently skipped.
#[doc(hidden)]
#[macro_export]
macro_rules! custom_trigger_blizzard_fields {
    // Base case: literal target â†’ skip.
    ($field:ident : $ty:ty => $target:literal) => {};
    // Base case: ident target â†’ emit method.
    ($field:ident : $ty:ty => $target:ident) => {
        fn $target(&self) -> ::core::option::Option<$ty> {
            ::core::option::Option::Some(
                ::core::clone::Clone::clone(&self.$field),
            )
        }
    };
    // Recurse: list of fields.
    ($($field:ident : $ty:ty => $target:tt),* $(,)?) => {
        $(
            $crate::custom_trigger_blizzard_fields! { $field : $ty => $target }
        )*
    };
}
