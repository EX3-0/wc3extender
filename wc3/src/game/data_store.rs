use crate::memory;

const BUFFER: usize = 0x04;
const LIMIT: usize = 0x10;

pub struct DataStore {
    ptr: usize,
}

impl DataStore {
    pub unsafe fn from_raw(ptr: usize) -> Option<Self> {
        if ptr == 0 {
            return None;
        }

        let store = Self { ptr };

        if unsafe { store.buffer() } == 0 || unsafe { store.capacity() } == 0 {
            return None;
        }

        Some(store)
    }

    pub unsafe fn capacity(&self) -> usize {
        unsafe { memory::read_i32(self.ptr + LIMIT) }.max(0) as usize
    }

    pub unsafe fn bytes(&self) -> Vec<u8> {
        unsafe { core::slice::from_raw_parts(self.buffer() as *const u8, self.capacity()) }.to_vec()
    }

    pub unsafe fn replace(&self, bytes: &[u8]) {
        let buffer = unsafe { self.buffer() };
        let capacity = unsafe { self.capacity() };

        unsafe {
            core::ptr::write_bytes(buffer as *mut u8, 0, capacity);
            core::ptr::copy_nonoverlapping(
                bytes.as_ptr(),
                buffer as *mut u8,
                bytes.len().min(capacity),
            );
        }
    }

    unsafe fn buffer(&self) -> usize {
        unsafe { memory::read_usize(self.ptr + BUFFER) }
    }
}
