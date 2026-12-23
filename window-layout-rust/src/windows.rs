use crate::geometry::{self, Limits, Rect, Side};
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicI32, Ordering};

type Hwnd = *mut c_void;

const WS_CHILD: isize = 0x4000_0000;
const GWL_STYLE: i32 = -16;
const WM_GETMINMAXINFO: u32 = 0x0024;
const WM_ENTERSIZEMOVE: u32 = 0x0231;
const WM_EXITSIZEMOVE: u32 = 0x0232;
const WM_NCDESTROY: u32 = 0x0082;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;
const SUBCLASS_ID: usize = 0x574c;
const MONITOR_DEFAULTTONEAREST: u32 = 2;

static AUTO_STATUS: AtomicI32 = AtomicI32::new(0);

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Default)]
struct MonitorInfo {
    size: u32,
    monitor: Rect,
    work: Rect,
    flags: u32,
}

#[repr(C)]
#[derive(Default)]
struct MinMaxInfo {
    reserved: Point,
    max_size: Point,
    max_position: Point,
    min_track: Point,
    max_track: Point,
}

struct State {
    start: Option<Rect>,
}

type SubclassProc = unsafe extern "system" fn(Hwnd, u32, usize, isize, usize, usize) -> isize;

#[link(name = "user32")]
extern "system" {
    fn IsWindow(hwnd: Hwnd) -> i32;
    fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
    fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
    fn GetParent(hwnd: Hwnd) -> Hwnd;
    fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn ClientToScreen(hwnd: Hwnd, point: *mut Point) -> i32;
    fn ScreenToClient(hwnd: Hwnd, point: *mut Point) -> i32;
    fn GetCursorPos(point: *mut Point) -> i32;
    fn MonitorFromWindow(hwnd: Hwnd, flags: u32) -> Hwnd;
    fn GetMonitorInfoW(monitor: Hwnd, info: *mut MonitorInfo) -> i32;
    fn GetDpiForWindow(hwnd: Hwnd) -> u32;
    fn SendMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
    fn SetWindowPos(
        hwnd: Hwnd,
        after: Hwnd,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> i32;
}

#[link(name = "comctl32")]
extern "system" {
    fn SetWindowSubclass(hwnd: Hwnd, proc: SubclassProc, id: usize, data: usize) -> i32;
    fn GetWindowSubclass(hwnd: Hwnd, proc: SubclassProc, id: usize, data: *mut usize) -> i32;
    fn RemoveWindowSubclass(hwnd: Hwnd, proc: SubclassProc, id: usize) -> i32;
    fn DefSubclassProc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcessId() -> u32;
    fn GetCurrentThreadId() -> u32;
    fn GetModuleHandleExW(flags: u32, name: *const u16, module: *mut Hwnd) -> i32;
}

unsafe fn valid_window(hwnd: Hwnd) -> bool {
    let mut pid = 0;
    IsWindow(hwnd) != 0
        && GetWindowThreadProcessId(hwnd, &mut pid) != 0
        && pid == GetCurrentProcessId()
}

unsafe fn is_owner_thread(hwnd: Hwnd) -> bool {
    GetWindowThreadProcessId(hwnd, ptr::null_mut()) == GetCurrentThreadId()
}

unsafe fn area(hwnd: Hwnd) -> Result<(Rect, Hwnd), i32> {
    if GetWindowLongPtrW(hwnd, GWL_STYLE) & WS_CHILD != 0 {
        let parent = GetParent(hwnd);
        if parent.is_null() {
            return Err(-3);
        }
        let mut rect = Rect::default();
        if GetClientRect(parent, &mut rect) == 0 {
            return Err(-3);
        }
        let mut start = Point {
            x: rect.left,
            y: rect.top,
        };
        let mut end = Point {
            x: rect.right,
            y: rect.bottom,
        };
        if ClientToScreen(parent, &mut start) == 0 || ClientToScreen(parent, &mut end) == 0 {
            return Err(-3);
        }
        Ok((
            Rect {
                left: start.x,
                top: start.y,
                right: end.x,
                bottom: end.y,
            },
            parent,
        ))
    } else {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info = MonitorInfo {
            size: std::mem::size_of::<MonitorInfo>() as u32,
            ..Default::default()
        };
        if monitor.is_null() || GetMonitorInfoW(monitor, &mut info) == 0 {
            return Err(-3);
        }
        Ok((info.work, ptr::null_mut()))
    }
}

unsafe fn perform(hwnd: Hwnd, side: Side) -> i32 {
    if !valid_window(hwnd) {
        return -1;
    }
    if !is_owner_thread(hwnd) {
        return -7;
    }
    let (bounds, parent) = match area(hwnd) {
        Ok(area) => area,
        Err(code) => return code,
    };
    let (Some(width), Some(height)) = (
        bounds.right.checked_sub(bounds.left),
        bounds.bottom.checked_sub(bounds.top),
    ) else {
        return -3;
    };
    if width <= 0 || height <= 0 {
        return -3;
    }
    let mut minmax = MinMaxInfo {
        min_track: Point { x: 1, y: 1 },
        max_track: Point {
            x: width,
            y: height,
        },
        ..Default::default()
    };
    SendMessageW(
        hwnd,
        WM_GETMINMAXINFO,
        0,
        (&mut minmax as *mut MinMaxInfo) as isize,
    );
    let limits = Limits {
        min_width: minmax.min_track.x,
        min_height: minmax.min_track.y,
        max_width: minmax.max_track.x,
        max_height: minmax.max_track.y,
    };
    let target = match geometry::snap(bounds, side, limits) {
        Some(target) => target,
        None => return -5,
    };
    let mut pos = Point {
        x: target.left,
        y: target.top,
    };
    if !parent.is_null() && ScreenToClient(parent, &mut pos) == 0 {
        return -3;
    }
    if SetWindowPos(
        hwnd,
        ptr::null_mut(),
        pos.x,
        pos.y,
        target.right - target.left,
        target.bottom - target.top,
        SWP_NOZORDER | SWP_NOACTIVATE,
    ) == 0
    {
        return -6;
    }
    0
}

pub unsafe fn snap_window(hwnd: Hwnd, side: i32) -> i32 {
    let side = match side {
        1 => Side::Left,
        2 => Side::Right,
        3 => Side::Top,
        4 => Side::Bottom,
        _ => return -2,
    };
    perform(hwnd, side)
}

pub fn last_auto_status() -> i32 {
    AUTO_STATUS.load(Ordering::Acquire)
}

unsafe fn edge(hwnd: Hwnd) -> Result<Option<Side>, i32> {
    let (bounds, _) = area(hwnd)?;
    let mut cursor = Point::default();
    if GetCursorPos(&mut cursor) == 0 {
        return Err(-3);
    }
    let dpi = GetDpiForWindow(hwnd);
    if dpi == 0 {
        return Err(-3);
    }
    let margin = ((12_i64 * i64::from(dpi) + 95) / 96).min(i64::from(i32::MAX));
    let x = i64::from(cursor.x);
    let y = i64::from(cursor.y);
    let left = i64::from(bounds.left);
    let right = i64::from(bounds.right);
    let top = i64::from(bounds.top);
    let bottom = i64::from(bounds.bottom);
    if x < left - margin || x > right + margin || y < top - margin || y > bottom + margin {
        return Ok(None);
    }
    Ok(if x <= left + margin {
        Some(Side::Left)
    } else if x >= right - margin {
        Some(Side::Right)
    } else if y <= top + margin {
        Some(Side::Top)
    } else if y >= bottom - margin {
        Some(Side::Bottom)
    } else {
        None
    })
}

unsafe extern "system" fn subclass(
    hwnd: Hwnd,
    msg: u32,
    wparam: usize,
    lparam: isize,
    id: usize,
    data: usize,
) -> isize {
    let state = data as *mut State;
    if msg == WM_NCDESTROY {
        if RemoveWindowSubclass(hwnd, subclass, id) != 0 {
            drop(Box::from_raw(state));
        }
        return DefSubclassProc(hwnd, msg, wparam, lparam);
    }
    if msg == WM_ENTERSIZEMOVE {
        let mut rect = Rect::default();
        (*state).start = if GetWindowRect(hwnd, &mut rect) != 0 {
            Some(rect)
        } else {
            None
        };
    }
    if msg == WM_EXITSIZEMOVE {
        let start = (*state).start.take();
        let result = DefSubclassProc(hwnd, msg, wparam, lparam);
        if !valid_window(hwnd) {
            return result;
        }
        let mut current = 0;
        if GetWindowSubclass(hwnd, subclass, id, &mut current) == 0 || current != data {
            return result;
        }
        let mut end = Rect::default();
        if let Some(start) = start {
            if GetWindowRect(hwnd, &mut end) == 0 {
                AUTO_STATUS.store(-3, Ordering::Release);
            } else if start.left != end.left || start.top != end.top {
                if i64::from(start.right) - i64::from(start.left)
                    == i64::from(end.right) - i64::from(end.left)
                    && i64::from(start.bottom) - i64::from(start.top)
                        == i64::from(end.bottom) - i64::from(end.top)
                {
                    let status = match edge(hwnd) {
                        Ok(Some(side)) => perform(hwnd, side),
                        Ok(None) => 0,
                        Err(code) => code,
                    };
                    AUTO_STATUS.store(status, Ordering::Release);
                }
            }
            return result;
        }
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

pub unsafe fn enable(hwnd: Hwnd) -> i32 {
    if !valid_window(hwnd) {
        return -1;
    }
    if !is_owner_thread(hwnd) {
        return -7;
    }
    let mut existing = 0;
    if GetWindowSubclass(hwnd, subclass, SUBCLASS_ID, &mut existing) != 0 {
        return 0;
    }
    // The host can unload a plugin while a window still has a native callback.
    let mut module = ptr::null_mut();
    if GetModuleHandleExW(0x1 | 0x4, subclass as *const () as *const u16, &mut module) == 0 {
        return -8;
    }
    let state = Box::into_raw(Box::new(State { start: None }));
    if SetWindowSubclass(hwnd, subclass, SUBCLASS_ID, state as usize) == 0 {
        drop(Box::from_raw(state));
        return -8;
    }
    AUTO_STATUS.store(0, Ordering::Release);
    0
}

pub unsafe fn disable(hwnd: Hwnd) -> i32 {
    if !valid_window(hwnd) {
        return -1;
    }
    if !is_owner_thread(hwnd) {
        return -7;
    }
    let mut data = 0;
    if GetWindowSubclass(hwnd, subclass, SUBCLASS_ID, &mut data) == 0 {
        return 0;
    }
    if RemoveWindowSubclass(hwnd, subclass, SUBCLASS_ID) == 0 {
        return -8;
    }
    drop(Box::from_raw(data as *mut State));
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[link(name = "user32")]
    extern "system" {
        fn CreateWindowExW(
            ex_style: u32,
            class: *const u16,
            title: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: Hwnd,
            instance: Hwnd,
            param: Hwnd,
        ) -> Hwnd;
        fn DestroyWindow(hwnd: Hwnd) -> i32;
    }

    unsafe fn hidden_window() -> Hwnd {
        let name: Vec<u16> = "STATIC\0".encode_utf16().collect();
        CreateWindowExW(
            0,
            name.as_ptr(),
            name.as_ptr(),
            0x80000000,
            50,
            50,
            200,
            150,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        )
    }

    #[test]
    fn hidden_window_can_be_snapped_and_registration_removed() {
        unsafe {
            let hwnd = hidden_window();
            assert!(!hwnd.is_null());
            assert_eq!(enable(hwnd), 0);
            assert_eq!(enable(hwnd), 0);
            let bounds = area(hwnd).unwrap().0;
            assert_eq!(snap_window(hwnd, 2), 0);
            let mut actual = Rect::default();
            assert_ne!(GetWindowRect(hwnd, &mut actual), 0);
            assert_eq!(actual.right, bounds.right);
            assert_eq!(actual.top, bounds.top);
            assert_eq!(disable(hwnd), 0);
            assert_eq!(disable(hwnd), 0);
            assert_ne!(DestroyWindow(hwnd), 0);
        }
    }

    #[test]
    fn rejects_calls_from_another_thread_and_cleans_up_on_destroy() {
        unsafe {
            let hwnd = hidden_window();
            assert!(!hwnd.is_null());
            let handle = hwnd as usize;
            let status = std::thread::spawn(move || {
                let window = handle as Hwnd;
                (enable(window), snap_window(window, 1))
            })
            .join()
            .unwrap();
            assert_eq!(status, (-7, -7));
            assert_eq!(enable(hwnd), 0);
            assert_ne!(DestroyWindow(hwnd), 0);
        }
    }

    #[test]
    fn move_messages_snap_only_the_registered_hidden_child() {
        unsafe {
            let mut cursor = Point::default();
            assert_ne!(GetCursorPos(&mut cursor), 0);
            let name: Vec<u16> = "STATIC\0".encode_utf16().collect();
            let parent = CreateWindowExW(
                0,
                name.as_ptr(),
                name.as_ptr(),
                0x80000000,
                cursor.x,
                cursor.y - 100,
                300,
                200,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            assert!(!parent.is_null());
            let child = CreateWindowExW(
                0,
                name.as_ptr(),
                name.as_ptr(),
                WS_CHILD as u32,
                30,
                20,
                100,
                80,
                parent,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            assert!(!child.is_null());
            assert_eq!(enable(child), 0);
            SendMessageW(child, WM_ENTERSIZEMOVE, 0, 0);
            assert_ne!(
                SetWindowPos(
                    child,
                    ptr::null_mut(),
                    1,
                    20,
                    100,
                    80,
                    SWP_NOZORDER | SWP_NOACTIVATE
                ),
                0
            );
            SendMessageW(child, WM_EXITSIZEMOVE, 0, 0);
            let mut actual = Rect::default();
            assert_ne!(GetWindowRect(child, &mut actual), 0);
            let bounds = area(child).unwrap().0;
            assert_eq!(actual.left, bounds.left);
            assert_eq!(actual.right - actual.left, 150);
            assert_eq!(actual.bottom - actual.top, 200);
            assert_eq!(disable(child), 0);
            assert_ne!(DestroyWindow(parent), 0);
        }
    }
}
