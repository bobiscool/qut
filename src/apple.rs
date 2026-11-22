use super::*;
use std::ffi::{c_char, CStr, CString};
extern "C" {
    fn fc_native(request: *const c_char) -> *mut c_char;
    fn free(buf: *mut c_char);
}
pub fn call(request: Value) -> Res<Value> {
    let s = CString::new(request.to_string()).map_err(|e| e.to_string())?;
    unsafe {
        let p = fc_native(s.as_ptr());
        if p.is_null() {
            return Err("native backend failed".into());
        }
        let reply = serde_json::from_slice::<Value>(CStr::from_ptr(p).to_bytes());
        free(p);
        let v = reply.map_err(|e| e.to_string())?;
        if let Some(e) = v["error"].as_str() {
            Err(e.into())
        } else {
            Ok(v)
        }
    }
}
