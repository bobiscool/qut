use super::*;

pub fn backend() -> Res<&'static str> {
    match env::var("QUT_BACKEND").as_deref() {
        Ok("web") => Ok("web"),
        #[cfg(windows)]
        Ok("mf") => Ok("mf"),
        #[cfg(target_os = "macos")]
        Ok("apple") => Ok("apple"),
        Err(env::VarError::NotPresent) | Ok("") => Ok(if cfg!(target_os = "macos") {
            "apple"
        } else if cfg!(windows) {
            "mf"
        } else {
            "web"
        }),
        _ => Err("unsupported QUT_BACKEND for this platform".into()),
    }
}
pub fn call(req: Value) -> Res<Value> {
    match backend()? {
        #[cfg(target_os = "macos")]
        "apple" => apple::call(req),
        #[cfg(windows)]
        "mf" => mf::call(req),
        _ => web::call(req),
    }
}
pub fn validate(v: &Value) -> Res<()> {
    if backend()? == "apple" {
        call(json!({"plan":v}))?;
    }
    // The portable renderer checks its own inputs and limits inside the same job.
    Ok(())
}
pub fn nonce() -> Res<String> {
    let mut bytes = [0u8; 16];
    #[cfg(unix)]
    {
        use std::io::Read;
        fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut bytes))
            .map_err(|e| e.to_string())?;
    }
    #[cfg(windows)]
    {
        #[link(name = "bcrypt")]
        extern "system" {
            fn BCryptGenRandom(
                handle: *mut std::ffi::c_void,
                buf: *mut u8,
                len: u32,
                flags: u32,
            ) -> i32;
        }
        let status = unsafe { BCryptGenRandom(std::ptr::null_mut(), bytes.as_mut_ptr(), 16, 2) };
        check(status == 0, "Windows random generator failed")?;
    }
    Ok(format!("{:032x}", u128::from_le_bytes(bytes)))
}
pub fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    let cmd = "/usr/bin/open";
    #[cfg(target_os = "linux")]
    let cmd = "xdg-open";
    #[cfg(windows)]
    let cmd = "explorer.exe";
    let _ = process::Command::new(cmd).arg(url).status();
}
