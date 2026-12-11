use krds_web_product::dom as d;

/// The host shim supplies JavaScript's setter `this` binding and executes at
/// document_start in MAIN world. It only delegates a Web API setter and emits an
/// event; every linting, selection, and replacement decision lives in Rust.
pub fn init() -> d::Result {
    let window = d::window()?;
    if d::property(window.as_ref(), "__krdsValueHookInstalled").as_bool() == Some(true) {
        return Ok(());
    }
    d::call(window.as_ref(), "__krdsInstallValueHook", &[])?;
    Ok(())
}
