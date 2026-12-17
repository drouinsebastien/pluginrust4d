use serde_json::{json, Value};
use std::collections::VecDeque;
use std::ffi::c_void;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

type Hwnd = *mut c_void;
type Hdc = *mut c_void;
type Handle = *mut c_void;
type Wndproc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[derive(Default)]
struct Client {
    open: bool,
    pumping: bool,
    actions: VecDeque<Value>,
    phase: String,
    message: String,
    notice_until: Option<Instant>,
    available: Vec<LobbyPlayer>,
    selected: usize,
    incoming: Option<String>,
    outgoing: Option<String>,
    role: String,
    word: String,
    guesses: String,
    errors: usize,
    input: String,
    submitted: bool,
    opponent_name: String,
}

struct LobbyPlayer {
    id: u64,
    name: String,
}

static CLIENT: OnceLock<Mutex<Client>> = OnceLock::new();
static WINDOW: AtomicIsize = AtomicIsize::new(0);
static CLASS_NAME: OnceLock<Vec<u16>> = OnceLock::new();
static CLASS_REGISTERED: OnceLock<bool> = OnceLock::new();

fn client() -> &'static Mutex<Client> {
    CLIENT.get_or_init(|| Mutex::new(Client::default()))
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct PaintStruct {
    hdc: Hdc,
    erase: i32,
    paint: Rect,
    restore: i32,
    inc_update: i32,
    reserved: [u8; 32],
}

#[repr(C)]
struct WndClassW {
    style: u32,
    wnd_proc: Option<Wndproc>,
    class_extra: i32,
    window_extra: i32,
    instance: Handle,
    icon: Handle,
    cursor: Handle,
    background: Handle,
    menu_name: *const u16,
    class_name: *const u16,
}

#[link(name = "user32")]
extern "system" {
    fn BeginPaint(hwnd: Hwnd, paint: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, paint: *const PaintStruct) -> i32;
    fn CreateMDIWindowW(
        class_name: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        instance: Handle,
        param: isize,
    ) -> Hwnd;
    fn DefMDIChildProcW(hwnd: Hwnd, message: u32, wparam: usize, lparam: isize) -> isize;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn DrawTextW(hdc: Hdc, text: *const u16, len: i32, rect: *mut Rect, format: u32) -> i32;
    fn EnumChildWindows(
        hwnd: Hwnd,
        callback: Option<unsafe extern "system" fn(Hwnd, isize) -> i32>,
        param: isize,
    ) -> i32;
    fn FillRect(hdc: Hdc, rect: *const Rect, brush: Handle) -> i32;
    fn GetClassNameW(hwnd: Hwnd, name: *mut u16, len: i32) -> i32;
    fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    fn IsWindow(hwnd: Hwnd) -> i32;
    fn PostMessageW(hwnd: Hwnd, message: u32, wparam: usize, lparam: isize) -> i32;
    fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    fn RegisterClassW(class: *const WndClassW) -> u16;
    fn SetFocus(hwnd: Hwnd) -> Hwnd;
    fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Handle;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> Handle;
    fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    fn CreateCompatibleBitmap(hdc: Hdc, width: i32, height: i32) -> Handle;
    fn SelectObject(hdc: Hdc, object: Handle) -> Handle;
    fn DeleteDC(hdc: Hdc) -> i32;
    fn DeleteObject(object: Handle) -> i32;
    fn BitBlt(
        target: Hdc,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        source: Hdc,
        sx: i32,
        sy: i32,
        rop: u32,
    ) -> i32;
    fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
    fn SetTextColor(hdc: Hdc, color: u32) -> u32;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}
fn rgb(r: u8, g: u8, b: u8) -> u32 {
    u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16)
}

struct BackBuffer {
    dc: Hdc,
    bitmap: Handle,
    previous: Handle,
}

impl BackBuffer {
    unsafe fn new(target: Hdc, width: i32, height: i32) -> Result<Self, &'static str> {
        if target.is_null() || width <= 0 || height <= 0 {
            return Err("Dimensions ou contexte de rendu invalides.");
        }
        let dc = CreateCompatibleDC(target);
        if dc.is_null() {
            return Err("Impossible de creer le contexte de rendu.");
        }
        let bitmap = CreateCompatibleBitmap(target, width, height);
        if bitmap.is_null() {
            if DeleteDC(dc) == 0 {
                eprintln!("[Pendu 4D] Impossible de liberer le contexte de rendu.");
            }
            return Err("Impossible de creer le tampon de rendu.");
        }
        let previous = SelectObject(dc, bitmap);
        if previous.is_null() || previous as isize == -1 {
            if DeleteDC(dc) == 0 {
                eprintln!("[Pendu 4D] Impossible de liberer le contexte de rendu.");
            }
            if DeleteObject(bitmap) == 0 {
                eprintln!("[Pendu 4D] Impossible de liberer le tampon de rendu.");
            }
            return Err("Impossible de selectionner le tampon de rendu.");
        }
        Ok(Self {
            dc,
            bitmap,
            previous,
        })
    }

    unsafe fn present(&self, target: Hdc, width: i32, height: i32) -> bool {
        BitBlt(target, 0, 0, width, height, self.dc, 0, 0, 0x00CC0020) != 0
    }
}

impl Drop for BackBuffer {
    fn drop(&mut self) {
        unsafe {
            let restored = SelectObject(self.dc, self.previous);
            if restored.is_null() || restored as isize == -1 {
                eprintln!("[Pendu 4D] Impossible de restaurer le contexte de rendu.");
            }
            if DeleteDC(self.dc) == 0 {
                eprintln!("[Pendu 4D] Impossible de liberer le contexte de rendu.");
            }
            if DeleteObject(self.bitmap) == 0 {
                eprintln!("[Pendu 4D] Impossible de liberer le tampon de rendu.");
            }
        }
    }
}

unsafe fn fill(hdc: Hdc, rect: Rect, color: u32) {
    let brush = CreateSolidBrush(color);
    if !brush.is_null() {
        FillRect(hdc, &rect, brush);
        DeleteObject(brush);
    }
}

unsafe fn text(hdc: Hdc, value: &str, mut rect: Rect, color: u32) {
    SetBkMode(hdc, 1);
    SetTextColor(hdc, color);
    DrawTextW(hdc, wide(value).as_ptr(), -1, &mut rect, 0x20 | 0x04);
}

unsafe fn gallows(hdc: Hdc, errors: usize) {
    let frame = rgb(110, 211, 220);
    let person = rgb(244, 154, 111);
    for (left, top, right, bottom) in [
        (25, 300, 180, 306),
        (55, 75, 61, 300),
        (55, 75, 150, 81),
        (144, 75, 150, 105),
    ] {
        fill(
            hdc,
            Rect {
                left,
                top,
                right,
                bottom,
            },
            frame,
        );
    }
    for (left, top, right, bottom) in [
        (130, 105, 164, 139),
        (145, 139, 150, 205),
        (120, 157, 145, 163),
        (150, 157, 175, 163),
        (125, 205, 145, 211),
        (150, 205, 170, 211),
    ]
    .into_iter()
    .take(errors)
    {
        fill(
            hdc,
            Rect {
                left,
                top,
                right,
                bottom,
            },
            person,
        );
    }
}

unsafe extern "system" fn proc(hwnd: Hwnd, message: u32, wparam: usize, lparam: isize) -> isize {
    match message {
        0x000F => {
            let mut paint: PaintStruct = std::mem::zeroed();
            let target = BeginPaint(hwnd, &mut paint);
            let mut rect: Rect = std::mem::zeroed();
            if target.is_null() || GetClientRect(hwnd, &mut rect) == 0 {
                eprintln!("[Pendu 4D] Impossible de preparer le dessin de la fenetre.");
                EndPaint(hwnd, &paint);
                return 0;
            }
            let width = rect.right - rect.left;
            let height = rect.bottom - rect.top;
            if width <= 0 || height <= 0 {
                EndPaint(hwnd, &paint);
                return 0;
            }
            let buffer = match BackBuffer::new(target, width, height) {
                Ok(buffer) => Some(buffer),
                Err(error) => {
                    eprintln!("[Pendu 4D] {error} Rendu direct utilise.");
                    None
                }
            };
            let hdc = buffer.as_ref().map_or(target, |buffer| buffer.dc);
            fill(hdc, rect, rgb(9, 17, 26));
            if let Ok(state) = client().lock() {
                text(
                    hdc,
                    &state.message,
                    Rect {
                        left: 18,
                        top: 6,
                        right: rect.right - 10,
                        bottom: 32,
                    },
                    rgb(225, 233, 238),
                );
                if state.phase == "lobby" {
                    text(
                        hdc,
                        "SALLE D'ATTENTE - Joueurs disponibles",
                        Rect {
                            left: 18,
                            top: 36,
                            right: rect.right - 10,
                            bottom: 60,
                        },
                        rgb(110, 211, 220),
                    );
                    if let Some(name) = &state.incoming {
                        text(
                            hdc,
                            &format!("Invitation de {name} : Entree pour accepter, R pour refuser"),
                            Rect {
                                left: 18,
                                top: 65,
                                right: rect.right - 10,
                                bottom: 90,
                            },
                            rgb(240, 214, 76),
                        );
                    } else if let Some(name) = &state.outgoing {
                        text(
                            hdc,
                            &format!("Invitation envoyee a {name} : R pour annuler"),
                            Rect {
                                left: 18,
                                top: 65,
                                right: rect.right - 10,
                                bottom: 90,
                            },
                            rgb(240, 214, 76),
                        );
                    } else {
                        text(
                            hdc,
                            "Haut / bas : choisir  |  Entree : inviter",
                            Rect {
                                left: 18,
                                top: 65,
                                right: rect.right - 10,
                                bottom: 90,
                            },
                            rgb(160, 177, 190),
                        );
                    }
                    let visible = ((rect.bottom - 135) / 25).max(1) as usize;
                    let first = state.selected / visible * visible;
                    for (line, player) in
                        state.available.iter().skip(first).take(visible).enumerate()
                    {
                        let top = 100 + line as i32 * 25;
                        if first + line == state.selected {
                            fill(
                                hdc,
                                Rect {
                                    left: 18,
                                    top,
                                    right: rect.right - 18,
                                    bottom: top + 23,
                                },
                                rgb(38, 67, 82),
                            );
                        }
                        text(
                            hdc,
                            &format!("{}  (#{} )", player.name, player.id),
                            Rect {
                                left: 25,
                                top,
                                right: rect.right - 25,
                                bottom: top + 23,
                            },
                            rgb(225, 233, 238),
                        );
                    }
                    if state.available.is_empty() {
                        text(
                            hdc,
                            "Aucun autre joueur disponible.",
                            Rect {
                                left: 18,
                                top: 100,
                                right: rect.right - 18,
                                bottom: 125,
                            },
                            rgb(160, 177, 190),
                        );
                    }
                    text(
                        hdc,
                        "Echap : quitter",
                        Rect {
                            left: 18,
                            top: rect.bottom - 28,
                            right: rect.right - 18,
                            bottom: rect.bottom - 4,
                        },
                        rgb(160, 177, 190),
                    );
                } else {
                    gallows(hdc, state.errors);
                    let lines = [
                        format!("Adversaire : {}", state.opponent_name),
                        format!(
                            "Role : {}",
                            if state.role == "chooser" {
                                "choisir le mot"
                            } else {
                                "deviner"
                            }
                        ),
                        if state.phase == "choosing" && state.role == "chooser" {
                            format!("Mot secret : {}", "*".repeat(state.input.len()))
                        } else {
                            format!(
                                "Mot : {}",
                                state
                                    .word
                                    .chars()
                                    .map(|c| c.to_string())
                                    .collect::<Vec<_>>()
                                    .join(" ")
                            )
                        },
                        format!("Lettres proposees : {}", state.guesses),
                        format!("Erreurs : {} / 6", state.errors),
                        if state.phase == "choosing" && state.role == "chooser" {
                            "Lettres A-Z, retour arriere, Entree pour valider".to_string()
                        } else if state.phase == "playing" && state.role == "guesser" {
                            "Tapez une lettre A-Z pour la proposer".to_string()
                        } else if state.phase == "won" || state.phase == "lost" {
                            "R : revenir a la salle d'attente".to_string()
                        } else {
                            "En attente de l'autre joueur".to_string()
                        },
                    ];
                    for (i, line) in lines.iter().enumerate() {
                        let top = 52 + i as i32 * 36;
                        text(
                            hdc,
                            line,
                            Rect {
                                left: 195,
                                top,
                                right: rect.right - 8,
                                bottom: top + 32,
                            },
                            rgb(225, 233, 238),
                        );
                    }
                }
            }
            if let Some(buffer) = buffer {
                if !buffer.present(target, width, height) {
                    eprintln!("[Pendu 4D] Impossible d'afficher le tampon de rendu.");
                }
            }
            EndPaint(hwnd, &paint);
            0
        }
        0x0100 => {
            if wparam == 0x1B {
                DestroyWindow(hwnd);
                return 0;
            }
            if let Ok(mut state) = client().lock() {
                let action = if state.phase == "lobby" {
                    match wparam {
                        0x26 => {
                            state.selected = state.selected.saturating_sub(1);
                            None
                        }
                        0x28 => {
                            state.selected =
                                (state.selected + 1).min(state.available.len().saturating_sub(1));
                            None
                        }
                        0x0D if state.incoming.is_some() => Some(json!("accept")),
                        0x0D if state.outgoing.is_none() => state
                            .available
                            .get(state.selected)
                            .map(|p| json!({"invite":p.id})),
                        0x52 if state.incoming.is_some() || state.outgoing.is_some() => {
                            Some(json!("decline"))
                        }
                        _ => None,
                    }
                } else {
                    match wparam {
                        0x08 if state.phase == "choosing"
                            && state.role == "chooser"
                            && !state.submitted =>
                        {
                            state.input.pop();
                            None
                        }
                        0x0D if state.phase == "choosing"
                            && state.role == "chooser"
                            && !state.submitted =>
                        {
                            if state.input.len() < 2 {
                                state.message =
                                    "Le mot doit contenir au moins deux lettres.".into();
                                None
                            } else {
                                state.submitted = true;
                                Some(json!({"word":state.input}))
                            }
                        }
                        0x52 if state.phase == "won" || state.phase == "lost" => {
                            Some(json!("lobby"))
                        }
                        _ => None,
                    }
                };
                if let Some(action) = action {
                    if state.actions.len() < 32 {
                        state.actions.push_back(action);
                    } else {
                        state.submitted = false;
                        state.message = "Trop d'actions en attente de synchronisation.".into();
                    }
                }
            }
            InvalidateRect(hwnd, std::ptr::null(), 0);
            0
        }
        0x0102 => {
            if let Some(letter) = char::from_u32(wparam as u32).filter(|c| c.is_ascii_alphabetic())
            {
                if let Ok(mut state) = client().lock() {
                    let letter = letter.to_ascii_uppercase();
                    if state.phase == "choosing" && state.role == "chooser" && !state.submitted {
                        if state.input.len() < 24 {
                            state.input.push(letter);
                        }
                    } else if state.phase == "playing" && state.role == "guesser" {
                        if state.actions.len() < 32 {
                            state.actions.push_back(json!({"guess":letter.to_string()}));
                        } else {
                            state.message = "Trop d'actions en attente de synchronisation.".into();
                        }
                    }
                }
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        0x0201 => {
            SetFocus(hwnd);
            0
        }
        0x0010 => {
            DestroyWindow(hwnd);
            0
        }
        0x0002 => {
            WINDOW.store(0, Ordering::Release);
            if let Ok(mut state) = client().lock() {
                state.open = false;
            }
            0
        }
        0x0014 => 1,
        _ => DefMDIChildProcW(hwnd, message, wparam, lparam),
    }
}

unsafe extern "system" fn find_mdi(hwnd: Hwnd, param: isize) -> i32 {
    let mut name = [0u16; 32];
    let length = GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32);
    if length == 9 && name[..9] == [77, 68, 73, 67, 108, 105, 101, 110, 116] {
        *(param as *mut Hwnd) = hwnd;
        0
    } else {
        1
    }
}

pub unsafe fn open(owner: isize) -> Result<Value, String> {
    let existing = WINDOW.load(Ordering::Acquire) as Hwnd;
    if !existing.is_null() && IsWindow(existing) != 0 {
        ShowWindow(existing, 1);
        return Ok(json!({"ok":true, "alreadyOpen":true}));
    }
    let owner = owner as Hwnd;
    if IsWindow(owner) == 0 {
        return Err("Fenetre principale invalide.".into());
    }
    let mut parent: Hwnd = std::ptr::null_mut();
    find_mdi(owner, &mut parent as *mut Hwnd as isize);
    if parent.is_null() {
        EnumChildWindows(owner, Some(find_mdi), &mut parent as *mut Hwnd as isize);
    }
    if parent.is_null() {
        return Err("Fenetre MDI 4D introuvable.".into());
    }
    let instance = GetModuleHandleW(std::ptr::null());
    if instance.is_null() {
        return Err("Module Windows introuvable.".into());
    }
    let name = CLASS_NAME.get_or_init(|| wide("Pendu4DDuelWindow"));
    let registered = CLASS_REGISTERED.get_or_init(|| {
        let class = WndClassW {
            style: 3,
            wnd_proc: Some(proc),
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: std::ptr::null_mut(),
            cursor: LoadCursorW(std::ptr::null_mut(), 32512usize as *const u16),
            background: std::ptr::null_mut(),
            menu_name: std::ptr::null(),
            class_name: name.as_ptr(),
        };
        RegisterClassW(&class) != 0
    });
    if !registered {
        return Err("Impossible d'enregistrer la fenetre.".into());
    }
    {
        let mut state = client().lock().map_err(|_| "Etat client indisponible.")?;
        if state.pumping {
            return Err("Fermeture de la partie precedente en cours, veuillez reessayer.".into());
        }
        *state = Client {
            open: true,
            pumping: true,
            message: "Connexion au serveur...".into(),
            ..Client::default()
        };
    }
    let hwnd = CreateMDIWindowW(
        name.as_ptr(),
        wide("Pendu Duel - 4D").as_ptr(),
        0x50CF0000,
        20,
        20,
        620,
        670,
        parent,
        instance,
        0,
    );
    if hwnd.is_null() {
        let mut state = client().lock().map_err(|_| "Etat client indisponible.")?;
        state.open = false;
        state.pumping = false;
        return Err("Impossible d'ouvrir la fenetre de jeu.".into());
    }
    WINDOW.store(hwnd as isize, Ordering::Release);
    ShowWindow(hwnd, 1);
    Ok(json!({"ok":true, "alreadyOpen":false}))
}

pub fn next() -> Result<Value, String> {
    let mut state = client().lock().map_err(|_| "Etat client indisponible.")?;
    let actions: Vec<_> = state.actions.drain(..).collect();
    Ok(json!({"ok":true,"open":state.open,"actions":actions}))
}

pub fn close() -> Result<Value, String> {
    let hwnd = WINDOW.load(Ordering::Acquire) as Hwnd;
    if !hwnd.is_null() && unsafe { PostMessageW(hwnd, 0x0010, 0, 0) } == 0 {
        return Err("Impossible de fermer la fenetre de jeu.".into());
    }
    Ok(json!({"ok":true}))
}

pub fn finish() -> Result<Value, String> {
    client()
        .lock()
        .map_err(|_| "Etat client indisponible.")?
        .pumping = false;
    Ok(json!({"ok":true}))
}

fn update_message(state: &mut Client, notice: Option<&str>, fallback: &str) {
    if let Some(notice) = notice {
        state.message = notice.to_owned();
        state.notice_until = Some(Instant::now() + Duration::from_secs(3));
    } else if state
        .notice_until
        .is_none_or(|until| Instant::now() >= until)
    {
        state.notice_until = None;
        state.message = fallback.to_owned();
    }
}

pub fn update(input: &str) -> Result<Value, String> {
    let value: Value = serde_json::from_str(input).map_err(|e| format!("JSON invalide : {e}"))?;
    let mut state = client().lock().map_err(|_| "Etat client indisponible.")?;
    if value.get("ok").and_then(Value::as_bool) != Some(true) {
        state.message = value
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("Erreur du serveur.")
            .to_owned();
    } else if value["state"].as_str() == Some("lobby") {
        let players = value["available"]
            .as_array()
            .ok_or("Liste de joueurs invalide.")?;
        let mut available = Vec::with_capacity(players.len());
        for player in players {
            available.push(LobbyPlayer {
                id: player["id"]
                    .as_u64()
                    .ok_or("Identifiant de joueur invalide.")?,
                name: player["name"]
                    .as_str()
                    .ok_or("Nom de joueur invalide.")?
                    .to_owned(),
            });
        }
        let selected_id = state.available.get(state.selected).map(|p| p.id);
        state.selected = selected_id
            .and_then(|id| available.iter().position(|p| p.id == id))
            .unwrap_or(0);
        state.available = available;
        state.incoming = value["incoming"].as_str().map(str::to_owned);
        state.outgoing = value["outgoing"].as_str().map(str::to_owned);
        state.phase = "lobby".into();
        state.input.clear();
        state.submitted = false;
        update_message(
            &mut state,
            value["notice"].as_str(),
            "Choisissez un adversaire.",
        );
    } else {
        let message = match value["state"].as_str() {
            Some("choosing") => "Le joueur qui a invite choisit un mot secret.",
            Some("playing") => "Partie en cours.",
            Some("won") => "Victoire ! R pour revenir a la salle.",
            Some("lost") => "Defaite ! R pour revenir a la salle.",
            _ => return Err("Etat de partie invalide.".into()),
        };
        state.word = value["word"].as_str().ok_or("Mot invalide.")?.to_owned();
        state.guesses = value["guesses"]
            .as_str()
            .ok_or("Lettres invalides.")?
            .to_owned();
        state.errors = value["errors"]
            .as_u64()
            .filter(|n| *n <= 6)
            .ok_or("Nombre d'erreurs invalide.")? as usize;
        state.opponent_name = value["opponent_name"]
            .as_str()
            .ok_or("Adversaire invalide.")?
            .to_owned();
        state.role = value["role"]
            .as_str()
            .filter(|r| *r == "chooser" || *r == "guesser")
            .ok_or("Role invalide.")?
            .to_owned();
        state.phase = value["state"]
            .as_str()
            .ok_or("Etat de partie invalide.")?
            .to_owned();
        if state.phase != "choosing" {
            state.input.clear();
            state.submitted = false;
        } else if value["notice"].is_string() {
            state.submitted = false;
        }
        update_message(&mut state, value["notice"].as_str(), message);
    }
    drop(state);
    let hwnd = WINDOW.load(Ordering::Acquire) as Hwnd;
    if !hwnd.is_null() {
        unsafe {
            InvalidateRect(hwnd, std::ptr::null(), 0);
        }
    }
    Ok(json!({"ok":true}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C)]
    struct MdiCreate {
        window_menu: Handle,
        first_child: u32,
    }

    #[link(name = "user32")]
    extern "system" {
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            title: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: Handle,
            instance: Handle,
            param: *const c_void,
        ) -> Hwnd;
        fn SendMessageW(hwnd: Hwnd, message: u32, wparam: usize, lparam: isize) -> isize;
    }

    #[test]
    fn hidden_window_handles_secret_entry_and_guesses() {
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let parent = CreateWindowExW(
                0,
                wide("STATIC").as_ptr(),
                wide("").as_ptr(),
                0,
                0,
                0,
                800,
                700,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            assert!(!parent.is_null());
            let create = MdiCreate {
                window_menu: std::ptr::null_mut(),
                first_child: 1,
            };
            let mdi = CreateWindowExW(
                0,
                wide("MDICLIENT").as_ptr(),
                wide("").as_ptr(),
                0x40000000,
                0,
                0,
                800,
                700,
                parent,
                std::ptr::null_mut(),
                instance,
                (&create as *const MdiCreate).cast(),
            );
            assert!(!mdi.is_null());
            open(parent as isize).unwrap();
            let hwnd = WINDOW.load(Ordering::Acquire) as Hwnd;
            update(
                &json!({"ok":true,"state":"lobby","available":[{"id":42,"name":"A"}],
                "incoming":null,"outgoing":null})
                .to_string(),
            )
            .unwrap();
            SendMessageW(hwnd, 0x0100, 0x0D, 0);
            assert_eq!(next().unwrap()["actions"], json!([{"invite":42}]));
            update(
                &json!({"ok":true,"state":"choosing","role":"chooser","word":"",
                "guesses":"","errors":0,"opponent_name":"A"})
                .to_string(),
            )
            .unwrap();
            for letter in "cat".bytes() {
                SendMessageW(hwnd, 0x0102, letter as usize, 0);
            }
            SendMessageW(hwnd, 0x0100, 0x08, 0);
            SendMessageW(hwnd, 0x0102, b'T' as usize, 0);
            SendMessageW(hwnd, 0x0100, 0x0D, 0);
            assert_eq!(next().unwrap()["actions"], json!([{"word":"CAT"}]));
            update(
                &json!({"ok":true,"state":"playing","role":"guesser","word":"___",
                "guesses":"","errors":0,"opponent_name":"A"})
                .to_string(),
            )
            .unwrap();
            SendMessageW(hwnd, 0x0102, b'c' as usize, 0);
            assert_eq!(next().unwrap()["actions"], json!([{"guess":"C"}]));
            DestroyWindow(parent);
            assert_eq!(next().unwrap()["open"], false);
            finish().unwrap();
        }
    }
}
