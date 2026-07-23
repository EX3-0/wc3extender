#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct StoredHandle {
    pub ref_count: i32,
    pub referent: usize,
    pub field_08: i32,
}
