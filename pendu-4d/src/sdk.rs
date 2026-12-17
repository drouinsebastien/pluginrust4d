use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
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
    handle: *mut *mut i8,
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
    text_handle: *mut *mut i8,
    clear_old_variable: i8,
    native_real: i8,
    nb_search_lines: i16,
}

type Callback = unsafe extern "system" fn(i16, *mut EngineBlock);

#[repr(C, packed(2))]
struct Initialization {
    version: i32,
    length: i32,
    cpu_type: i32,
    callback: Option<Callback>,
    supported_version: i32,
    callback_ex: Option<Callback>,
}

static CALLBACK: AtomicUsize = AtomicUsize::new(0);

pub unsafe fn initialize(parameters: *mut c_void) {
    let init = parameters.cast::<Initialization>();
    let callback = std::ptr::addr_of!((*init).callback_ex).read_unaligned();
    CALLBACK.store(callback.map_or(0, |f| f as usize), Ordering::Release);
    std::ptr::addr_of_mut!((*init).supported_version).write_unaligned(0x1400);
}

unsafe fn callback() -> Result<Callback, String> {
    let address = CALLBACK.load(Ordering::Acquire);
    if address == 0 {
        Err("Callback SDK 4D indisponible.".into())
    } else {
        Ok(std::mem::transmute::<usize, Callback>(address))
    }
}

pub unsafe fn main_window() -> Result<isize, String> {
    let mut block: EngineBlock = std::mem::zeroed();
    callback()?(-719, &mut block);
    let error = block.error;
    if error != 0 {
        return Err(format!("Fenetre 4D indisponible : erreur {error}."));
    }
    let window = block.param1;
    if window == 0 {
        return Err("Fenetre principale 4D indisponible.".into());
    }
    Ok(window)
}

pub unsafe fn parameter(parameters: *mut c_void) -> Result<String, String> {
    if parameters.is_null() {
        return Err("Parametres 4D absents.".into());
    }
    let ptr = parameters.cast::<*mut Unistring>().read_unaligned();
    if ptr.is_null() {
        return Err("Parametre texte 4D absent.".into());
    }
    let value = ptr.read_unaligned();
    let length = value.length;
    let string = value.string;
    if !(0..=1024 * 1024).contains(&length) || (length != 0 && string.is_null()) {
        return Err("Chaine 4D invalide ou trop longue.".into());
    }
    if length == 0 {
        return Ok(String::new());
    }
    String::from_utf16(std::slice::from_raw_parts(string, length as usize))
        .map_err(|_| "Chaine 4D UTF-16 invalide.".into())
}

pub unsafe fn return_text(result: *mut c_void, text: &str) -> Result<(), String> {
    if result.is_null() {
        return Err("Resultat 4D absent.".into());
    }
    let destination = result.cast::<*mut Unistring>().read_unaligned();
    if destination.is_null() {
        return Err("Destination texte 4D absente.".into());
    }
    let mut units: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let mut block: EngineBlock = std::mem::zeroed();
    block.uni_string1 = destination.read_unaligned();
    block.handle = units.as_mut_ptr().cast();
    callback()?(-613, &mut block);
    let error = block.error;
    if error != 0 {
        return Err(format!("Erreur SDK 4D {error} (selecteur -613)."));
    }
    destination.write_unaligned(block.uni_string1);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_layout_matches_sdk() {
        assert_eq!(std::mem::size_of::<EngineBlock>(), 1522);
        assert_eq!(std::mem::size_of::<Initialization>(), 32);
    }
}
