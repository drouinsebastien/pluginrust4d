use std::ffi::c_void;

const INIT_PLUGIN: i32 = -1;
const SERVER_INIT_PLUGIN: i32 = -200;
const SUPPORTED_API_VERSION: i32 = 0x0000_1400;
const COMMAND_RUST_POC: i32 = 1;

type Call4d = unsafe extern "system" fn(i16, *mut c_void);

#[repr(C, packed(2))]
struct PackInitBlock {
    version: i32,
    length: i32,
    cpu_type: i32,
    call_4d: Option<Call4d>,
    supported_version: i32,
    call_4d_ex: Option<Call4d>,
}

unsafe fn plugin_main(selector: i32, result: *mut c_void) {
    if selector == COMMAND_RUST_POC && !result.is_null() {
        result.cast::<i32>().write_unaligned(42);
    }
}

#[no_mangle]
pub unsafe extern "system" fn FourDPackex(
    selector: i32,
    parameters: *mut c_void,
    _data: *mut *mut c_void,
    result: *mut c_void,
) {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if (selector == INIT_PLUGIN || selector == SERVER_INIT_PLUGIN) && !parameters.is_null() {
            let initialization = parameters.cast::<PackInitBlock>();
            std::ptr::addr_of_mut!((*initialization).supported_version)
                .write_unaligned(SUPPORTED_API_VERSION);
        }

        plugin_main(selector, result);
    }));

    if outcome.is_err() && selector == COMMAND_RUST_POC && !result.is_null() {
        result.cast::<i32>().write_unaligned(0);
    }
}

#[cfg(test)]
mod tests {
    use super::{plugin_main, PackInitBlock, COMMAND_RUST_POC};

    #[test]
    fn demo_command_returns_42() {
        let mut result: i32 = 0;
        unsafe { plugin_main(COMMAND_RUST_POC, std::ptr::addr_of_mut!(result).cast()) };

        assert_eq!(result, 42);
    }

    #[test]
    fn plugin_initialization_layout_matches_sdk() {
        assert_eq!(std::mem::size_of::<PackInitBlock>(), 32);
    }
}