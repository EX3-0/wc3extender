use wc3::game::custom_object_data::CustomObjectData;
use wc3::game::data_store::DataStore;
use wc3::mapfmt::{ObjectData, ObjectDataFormatVersion, ObjectDataKind};

use crate::addresses;
use crate::hooks;
use crate::logging;
use crate::maps::hooks as map_hooks;

pub unsafe extern "C" fn process_object_data(
    data: usize,
    write: i32,
    owner: usize,
) -> i32 {
    if write == 0 {
        unsafe { downgrade(data, owner) };
    }

    let tramp = hooks::trampoline(addresses::get().map_format.process_object_data)
        .expect("process_object_data trampoline missing");
    let original: map_hooks::ProcessObjectDataFn = unsafe { core::mem::transmute(tramp) };
    unsafe { original(data, write, owner) }
}

unsafe fn downgrade(data: usize, owner: usize) {
    let Some(store) = (unsafe { DataStore::from_raw(data) }) else {
        return;
    };

    let Some(owner) = (unsafe { CustomObjectData::from_raw(owner) }) else {
        return;
    };

    let Some(kind) = unsafe { owner.extension() }.and_then(ObjectDataKind::from_extension) else {
        return;
    };

    match ObjectData::from_bytes(&unsafe { store.bytes() }, kind) {
        Ok(mut objects) => {
            if objects.format_version > ObjectDataFormatVersion::TFT {
                objects.format_version = ObjectDataFormatVersion::TFT;

                match objects.to_bytes() {
                    Ok(downgraded) => unsafe { store.replace(&downgraded) },
                    Err(e) => {
                        logging::error(&format!("maps: object data downgrade failed: {e}"))
                    }
                }
            }
        }
        Err(e) => logging::error(&format!("maps: failed to parse object data: {e}")),
    }
}
