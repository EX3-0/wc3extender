//! Typed Warcraft 1.29 frame model/sprite operations.
//!
//! Engine addresses and calling conventions are isolated here. Higher layers
//! should pass validated frame pointers and engine-owned C-string pointers;
//! they must not reproduce CSpriteFrame/CSpriteUber ABI details.

use crate::addresses;

use super::frame_registry;
use super::frame_type::FrameType;

type CModelFrameAddModelFn =
    unsafe extern "thiscall" fn(usize, *const i8, i32) -> i32;
type CStatusBarSetArtFn =
    unsafe extern "thiscall" fn(usize, *const i8, i32) -> i32;
type CSpriteFrameSetArtFn =
    unsafe extern "thiscall" fn(usize, *const i8, i32, i32) -> i32;
type CSpriteFrameGetSpriteFn =
    unsafe extern "thiscall" fn(usize) -> usize;

type HTokenizerFn = unsafe extern "C" fn() -> usize;
type CSpriteUberSetModelExFn = unsafe extern "C" fn(
    usize,
    *const i8,
    usize,
    usize,
    usize,
    i32,
    u32,
    usize,
);

type CSpriteUberSetAnimationFn =
    unsafe extern "C" fn(usize, *const i32, i32, i32) -> i32;

/// Resolve the `CSpriteUber` owned by a sprite frame, if any.
///
/// Uses the engine's `CSpriteFrame::GetSprite`. Returns 0 when the frame owns
/// no sprite.
pub unsafe fn sprite_of(frame: usize) -> usize {
    if frame == 0
        || unsafe { frame_registry::frame_type(frame) } != FrameType::CSpriteFrame
    {
        return 0;
    }

    let addrs = addresses::get();
    let get_sprite: CSpriteFrameGetSpriteFn =
        unsafe { core::mem::transmute(addrs.frames.c_sprite_frame_get_sprite) };
    unsafe { get_sprite(frame) }
}

/// Set a model on a supported frame.
///
/// For `CSpriteFrame`, Warcraft's public behavior is a two-stage operation:
/// `CSpriteFrame::SetArt` builds/attaches the sprite, then
/// `CSpriteUber::SetModelEx` refreshes the resulting sprite with the requested
/// model. The tokenizer objects and callback are engine-owned singletons.
pub unsafe fn set_frame_model(
    frame: usize,
    model_path: *const i8,
    model_type: i32,
    flag: i32,
) -> bool {
    if frame == 0
        || model_path.is_null()
        || !unsafe { frame_registry::is_valid(frame) }
    {
        return false;
    }

    let addrs = addresses::get();

    match unsafe { frame_registry::frame_type(frame) } {
        FrameType::CModelFrame => {
            let set_model: CModelFrameAddModelFn =
                unsafe { core::mem::transmute(addrs.frames.c_model_frame_add_model) };
            unsafe { set_model(frame, model_path, model_type) };
            true
        }
        FrameType::CSpriteFrame => {
            // Mirror W3CE.Natives.Ce Frame.FrameSetModel exactly:
            //   ((CSpriteFrame*)frame)->SetModel(path, modelType);   // = SetArt
            //   if (frame->Sprite != null)
            //       (*frame->Sprite)->SetModelEx(path);
            //
            // CSpriteUber.SetModelEx evaluates the tokenizer singletons as
            //   a  = HTOKENIZER__Unknown2()
            //   a2 = HTOKENIZER__Unknown3()
            //   a3 = HTOKENIZER__Unknown()
            // then calls CSpriteUber__SetModelEx(sprite, path, a3, a2, a, 8, 0, cb).
            let set_art: CSpriteFrameSetArtFn =
                unsafe { core::mem::transmute(addrs.frames.c_sprite_frame_set_art) };
            unsafe { set_art(frame, model_path, model_type, flag) };

            let sprite = unsafe { sprite_of(frame) };
            if sprite == 0 {
                return true;
            }

            let tokenizer: HTokenizerFn =
                unsafe { core::mem::transmute(addrs.frames.htokenizer_unknown) };
            let tokenizer_2: HTokenizerFn =
                unsafe { core::mem::transmute(addrs.frames.htokenizer_unknown_2) };
            let tokenizer_3: HTokenizerFn =
                unsafe { core::mem::transmute(addrs.frames.htokenizer_unknown_3) };
            let set_model_ex: CSpriteUberSetModelExFn =
                unsafe { core::mem::transmute(addrs.frames.c_sprite_uber_set_model_ex) };

            let arg_a = unsafe { tokenizer_2() };
            let arg_a2 = unsafe { tokenizer_3() };
            let arg_a3 = unsafe { tokenizer() };
            unsafe {
                set_model_ex(
                    sprite,
                    model_path,
                    arg_a3,
                    arg_a2,
                    arg_a,
                    8,
                    0,
                    addrs.frames.c_sprite_uber_set_model_ex_callback,
                )
            };
            true
        }
        FrameType::CStatusBar => {
            let set_art: CStatusBarSetArtFn =
                unsafe { core::mem::transmute(addrs.frames.c_status_bar_set_art) };
            unsafe { set_art(frame, model_path, model_type) };
            true
        }
        _ => false,
    }
}

/// Animate a sprite frame if it currently owns a sprite.
pub unsafe fn set_frame_sprite_animate(
    frame: usize,
    primary_prop: i32,
    flags: i32,
) -> bool {
    let sprite = unsafe { sprite_of(frame) };
    if sprite == 0 {
        return false;
    }

    let addrs = addresses::get();
    let set_animation: CSpriteUberSetAnimationFn =
        unsafe { core::mem::transmute(addrs.frames.c_sprite_uber_set_animation) };
    unsafe { set_animation(sprite, &primary_prop, 1, flags) };
    true
}
