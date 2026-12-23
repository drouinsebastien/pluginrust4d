mod geometry;
#[cfg(windows)]
mod windows;

use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

const INIT_PLUGIN: i32 = -1;
const SERVER_INIT_PLUGIN: i32 = -200;
const API_VERSION: i32 = 0x1400;
const EX_GET_HWND: i16 = -161;
const SNAP: i32 = 1;
const ENABLE: i32 = 2;
const DISABLE: i32 = 3;
const LAST_AUTO_STATUS: i32 = 4;
const SNAP_WINDOW: i32 = 5;
const ENABLE_WINDOW: i32 = 6;
const DISABLE_WINDOW: i32 = 7;

type Call4d = unsafe extern "system" fn(i16, *mut EngineBlock);

#[repr(C, packed(2))]
struct Unistring {
    length: i32,
    string: *mut u16,
    reserved1: i32,
    reserved2: i32,
}

#[repr(C, packed(2))]
struct Date {
    day: i16,
    month: i16,
    year: i16,
}

#[repr(C, packed(2))]
struct EngineBlock {
    u_name: [u16; 256],
    u_string: [u16; 256],
    uni_string1: Unistring,
    uni_string2: Unistring,
    picture: *mut c_void,
    ptr1: *mut c_void,
    ptr2: *mut c_void,
    ptr3: *mut c_void,
    table: i16,
    field: i16,
    record: i32,
    many_to_one: i8,
    one_to_many: i8,
    name: [i8; 256],
    handle: *mut c_void,
    error: i16,
    param1: isize,
    param2: isize,
    param3: isize,
    param4: isize,
    real: f64,
    filler: i16,
    date: Date,
    longint: i32,
    short: i16,
    string: [i8; 82],
    text_size: i16,
    text_handle: *mut c_void,
    clear_old_variable: i8,
    native_real: i8,
    nb_search_lines: i16,
}

#[repr(C, packed(2))]
struct PackInitBlock {
    version: i32,
    length: i32,
    cpu_type: i32,
    call_4d: Option<Call4d>,
    supported_version: i32,
    call_4d_ex: Option<Call4d>,
}

static CALL_4D: AtomicUsize = AtomicUsize::new(0);

unsafe fn window_from_callback(callback: Call4d, reference: i32) -> Option<*mut c_void> {
    let mut block: EngineBlock = std::mem::zeroed();
    block.handle = reference as isize as *mut c_void;
    callback(EX_GET_HWND, &mut block);
    let error = std::ptr::addr_of!(block.error).read_unaligned();
    let hwnd = std::ptr::addr_of!(block.handle).read_unaligned();
    if error == 0 && !hwnd.is_null() {
        Some(hwnd)
    } else {
        None
    }
}

unsafe fn window(reference: i32) -> Option<*mut c_void> {
    let address = CALL_4D.load(Ordering::Acquire);
    if address == 0 {
        return None;
    }
    let callback: Call4d = std::mem::transmute(address);
    window_from_callback(callback, reference)
}

unsafe fn long_parameter(parameters: *mut c_void, index: usize) -> Option<i32> {
    if parameters.is_null() {
        return None;
    }
    let slot = parameters.cast::<*mut i32>().add(index).read_unaligned();
    if slot.is_null() {
        None
    } else {
        Some(slot.read_unaligned())
    }
}

#[no_mangle]
pub unsafe extern "system" fn FourDPackex(
    selector: i32,
    parameters: *mut c_void,
    _data: *mut *mut c_void,
    result: *mut c_void,
) {
    if (selector == INIT_PLUGIN || selector == SERVER_INIT_PLUGIN) && !parameters.is_null() {
        let init = parameters.cast::<PackInitBlock>();
        let callback = std::ptr::addr_of!((*init).call_4d_ex).read_unaligned();
        CALL_4D.store(callback.map_or(0, |f| f as usize), Ordering::Release);
        std::ptr::addr_of_mut!((*init).supported_version).write_unaligned(API_VERSION);
        return;
    }
    if !matches!(
        selector,
        SNAP | ENABLE | DISABLE | LAST_AUTO_STATUS | SNAP_WINDOW | ENABLE_WINDOW | DISABLE_WINDOW
    ) || result.is_null()
    {
        return;
    }
    #[cfg(windows)]
    let status = match selector {
        LAST_AUTO_STATUS => windows::last_auto_status(),
        SNAP => match (window(0), long_parameter(parameters, 0)) {
            (Some(window), Some(side)) => windows::snap_window(window, side),
            _ => -1,
        },
        ENABLE => window(0).map_or(-1, |window| windows::enable(window)),
        DISABLE => window(0).map_or(-1, |window| windows::disable(window)),
        SNAP_WINDOW => match (
            long_parameter(parameters, 0)
                .filter(|reference| *reference != 0)
                .and_then(|reference| window(reference)),
            long_parameter(parameters, 1),
        ) {
            (Some(window), Some(side)) => windows::snap_window(window, side),
            _ => -1,
        },
        ENABLE_WINDOW | DISABLE_WINDOW => {
            match long_parameter(parameters, 0)
                .filter(|reference| *reference != 0)
                .and_then(|reference| window(reference))
            {
                Some(window) if selector == ENABLE_WINDOW => windows::enable(window),
                Some(window) => windows::disable(window),
                None => -1,
            }
        }
        _ => unreachable!(),
    };
    #[cfg(not(windows))]
    let status = -9;
    result.cast::<isize>().write_unaligned(status as isize);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdk_structures_match_bundled_sdk() {
        assert_eq!(std::mem::size_of::<PackInitBlock>(), 32);
        assert_eq!(std::mem::size_of::<EngineBlock>(), 1522);
    }

    #[test]
    fn passes_4d_window_reference_to_sdk_and_checks_result() {
        unsafe extern "system" fn callback(selector: i16, block: *mut EngineBlock) {
            assert_eq!(selector, EX_GET_HWND);
            let reference = std::ptr::addr_of!((*block).handle).read_unaligned() as isize;
            match reference {
                123 => {
                    std::ptr::addr_of_mut!((*block).handle).write_unaligned(456usize as *mut c_void)
                }
                124 => std::ptr::addr_of_mut!((*block).error).write_unaligned(1),
                _ => std::ptr::addr_of_mut!((*block).handle).write_unaligned(std::ptr::null_mut()),
            }
        }
        unsafe {
            assert_eq!(
                window_from_callback(callback, 123),
                Some(456usize as *mut c_void)
            );
            assert_eq!(window_from_callback(callback, 124), None);
            assert_eq!(window_from_callback(callback, 0), None);
        }
    }

    #[test]
    fn reads_each_plugin_long_parameter() {
        let mut reference = 123_i32;
        let mut side = 2_i32;
        let mut slots = [&mut reference as *mut i32, &mut side as *mut i32];
        unsafe {
            let params = slots.as_mut_ptr().cast();
            assert_eq!(long_parameter(params, 0), Some(123));
            assert_eq!(long_parameter(params, 1), Some(2));
            assert_eq!(long_parameter(std::ptr::null_mut(), 0), None);
            slots[1] = std::ptr::null_mut();
            assert_eq!(long_parameter(slots.as_mut_ptr().cast(), 1), None);
        }
    }
}
