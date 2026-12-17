mod sdk;
mod server;
mod window;

use serde_json::{json, Value};
use std::ffi::c_void;

unsafe fn command(selector: i32, parameters: *mut c_void) -> Result<Value, String> {
    match selector {
        1 => window::open(sdk::main_window()?),
        2 => window::next(),
        3 => window::update(&sdk::parameter(parameters)?),
        4 => server::request(&sdk::parameter(parameters)?),
        5 => window::close(),
        6 => window::finish(),
        _ => Err("Commande inconnue.".into()),
    }
}

/// # Safety
/// Appele par 4D avec les pointeurs correspondant a son ABI.
#[no_mangle]
pub unsafe extern "system" fn FourDPackex(
    selector: i32,
    parameters: *mut c_void,
    _data: *mut *mut c_void,
    result: *mut c_void,
) {
    if matches!(selector, -1 | -200) && !parameters.is_null() {
        sdk::initialize(parameters);
        return;
    }
    if !(1..=6).contains(&selector) {
        return;
    }
    let response = match std::panic::catch_unwind(|| command(selector, parameters)) {
        Ok(Ok(response)) => response,
        Ok(Err(message)) => json!({"ok":false,"error":message}),
        Err(_) => json!({"ok":false,"error":"Erreur interne du plugin."}),
    };
    if let Err(error) = sdk::return_text(result, &response.to_string()) {
        eprintln!("[Pendu 4D] {error}");
    }
}
