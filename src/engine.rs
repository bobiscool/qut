use super::*;

pub fn backend() -> Res<&'static str> {
    match env::var("QUT_BACKEND").as_deref() {
        Ok("web") => Ok("web"),
        #[cfg(target_os = "macos")]
        Ok("apple") => Ok("apple"),
        Err(env::VarError::NotPresent) | Ok("") => Ok(if cfg!(target_os = "macos") {
            "apple"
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
