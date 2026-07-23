use crate::addresses;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Key {
    pub a: i32,
    pub b: i32,
}

impl Key {
    pub const NONE: Self = Self { a: -1, b: -1 };

    pub const fn new(a: i32, b: i32) -> Self {
        Self { a, b }
    }

    pub fn is_none(self) -> bool {
        (self.a & self.b) == -1
    }

    pub unsafe fn lookup(self) -> usize {
        if self.is_none() {
            return 0;
        }

        let f: unsafe extern "C" fn(i32, i32) -> usize =
            unsafe { core::mem::transmute(addresses::get().key.lookup) };
        unsafe { f(self.a, self.b) }
    }
}
