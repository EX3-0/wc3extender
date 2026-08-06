use crate::memory;

const GET_EXTENSION_SLOT: usize = 4;
const MAX_EXTENSION_LEN: usize = 16;

pub struct CustomObjectData {
    ptr: usize,
}

impl CustomObjectData {
    pub unsafe fn from_raw(ptr: usize) -> Option<Self> {
        if ptr == 0 {
            return None;
        }

        Some(Self { ptr })
    }

    pub unsafe fn extension(&self) -> Option<&[u8]> {
        let vtable = unsafe { memory::read_usize(self.ptr) };
        if vtable == 0 {
            return None;
        }

        let slot = vtable + GET_EXTENSION_SLOT * core::mem::size_of::<usize>();
        let entry = unsafe { memory::read_usize(slot) };
        if entry == 0 {
            return None;
        }

        let get_extension: unsafe extern "thiscall" fn(usize) -> *const u8 =
            unsafe { core::mem::transmute(entry) };

        let text = unsafe { get_extension(self.ptr) };
        if text.is_null() {
            return None;
        }

        let mut len = 0;
        while len < MAX_EXTENSION_LEN && unsafe { *text.add(len) } != 0 {
            len += 1;
        }

        Some(unsafe { core::slice::from_raw_parts(text, len) })
    }
}
