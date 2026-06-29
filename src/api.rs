use prost::Message;

use crate::db::test_sqlite;

#[repr(C)]
pub struct Bytes {
    ptr: *mut u8,
    len: usize,
}

impl From<Vec<u8>> for Bytes {
    fn from(vec: Vec<u8>) -> Self {
        let boxed = vec.into_boxed_slice();
        let len = boxed.len();
        let ptr = Box::into_raw(boxed) as *mut u8;
        Bytes { ptr, len }
    }
}

fn get_null() -> Bytes {
    Bytes {
        ptr: std::ptr::null_mut(),
        len: 0,
    }
}

impl Bytes {
    pub unsafe fn free(self) {
        if !self.ptr.is_null() && self.len > 0 {
            let fat_ptr = std::ptr::slice_from_raw_parts_mut(self.ptr, self.len);
            let _ = unsafe { Box::from_raw(fat_ptr) };
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn test() -> Bytes {
    test_sqlite().map(|x| x.encode_to_vec().into()).unwrap_or_else(|_| get_null())
}

#[unsafe(no_mangle)]
pub extern "C" fn free_message(bytes: Bytes) {
    unsafe {
        bytes.free();
    }
}
