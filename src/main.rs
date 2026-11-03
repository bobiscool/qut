// Qut • timing is always in project frames. Source files are never edited.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    env,
    ffi::{c_char, CStr, CString},
    fs,
    path::Path,
    process,
};
type Res<T> = Result<T, String>;
extern "C" {
    fn fc_native(request: *const c_char) -> *mut c_char;
    fn free(buf: *mut c_char);
}
