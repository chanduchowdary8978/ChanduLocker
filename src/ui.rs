use std::{cell::Cell, f64::consts::PI, path::{Path, PathBuf}, ptr::{null, null_mut}};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleW, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};
use zeroize::Zeroizing;
use ChanduLocker::*;

const R: i32 = 230;
type Item = (&'static str, &'static str, u32); // icon, label, 0x00BBGGRR
const MAIN: &[Item] = &[("\u{E72E}", "Lock folder", 0x00F6823B), ("\u{E785}", "Temporary unlock", 0x0081B910), ("\u{E8D7}", "Change password", 0x00F65C8B), ("\u{E72C}", "Recovery", 0x001673F9),
    ("\u{E945}", "Quick lock", 0x00D4B606), ("\u{E785}", "Permanent unlock", 0x004444EF), ("\u{E823}", "Auto lock", 0x00F16663), ("\u{E713}", "Settings", 0x008B7464)];
const TIMES: &[Item] = &[("\u{E823}", "1 minute", 0x00F6823B), ("\u{E823}", "5 minutes", 0x0081B910), ("\u{E823}", "10 minutes", 0x00F65C8B), ("\u{E823}", "30 minutes", 0x001673F9), ("\u{E711}", "Disabled", 0x004444EF)];
const RECOVER: &[Item] = &[("\u{E8D7}", "Change password", 0x001673F9), ("\u{E785}", "Permanent unlock", 0x004444EF)];
const SETTINGS: &[Item] = &[("\u{E823}", "Auto-lock time", 0x00F6823B), ("\u{E7E8}", "Start at sign-in", 0x0081B910), ("\u{E946}", "About and recovery", 0x00F65C8B)];
thread_local! {
    static SEL: Cell<usize> = Cell::new(0);
    static ITEMS: Cell<&'static [Item]> = Cell::new(MAIN);
    static MASK: Cell<u32> = Cell::new(255);
    static GROW: Cell<[i32; 8]> = Cell::new([0; 8]);
}
fn enabled(i: usize) -> bool { MASK.get() >> i & 1 == 1 }
fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
fn msg(text: &str, flags: u32) -> i32 { unsafe { MessageBoxW(null_mut::<core::ffi::c_void>() as _, w(text).as_ptr(), w("ChanduLocker").as_ptr(), flags | MB_SETFOREGROUND) } }

unsafe fn text(dc: HDC, s: &str, x: i32, y: i32, wd: i32, h: i32, size: i32) {
    let face = if s.starts_with(|c| ('\u{E000}'..='\u{F8FF}').contains(&c)) { "Segoe MDL2 Assets" } else { "Segoe UI" };
    let f = CreateFontW(-size, 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 5, 0, w(face).as_ptr());
    let old = SelectObject(dc, f);
    let mut r = RECT { left: x - wd / 2, top: y - h / 2, right: x + wd / 2, bottom: y + h / 2 };
    DrawTextW(dc, w(s).as_ptr(), -1, &mut r, DT_CENTER | DT_WORDBREAK | DT_NOPREFIX);
    SelectObject(dc, old);
    DeleteObject(f);
}
unsafe fn disc(dc: HDC, color: u32, r: i32, a: Option<(f64, f64)>) {
    let b = CreateSolidBrush(color);
    let pen = SelectObject(dc, GetStockObject(NULL_PEN));
    let old = SelectObject(dc, b);
    let pt = |t: f64| ((R as f64 + 300.0 * t.cos()) as i32, (R as f64 + 300.0 * t.sin()) as i32);
    match a {
        Some((from, to)) => { let (s, e) = (pt(to), pt(from)); Pie(dc, R - r, R - r, R + r, R + r, s.0, s.1, e.0, e.1); }
        None => { Ellipse(dc, R - r, R - r, R + r, R + r); }
    }
    SelectObject(dc, old);
    SelectObject(dc, pen);
    DeleteObject(b);
}
unsafe fn draw(dc: HDC) {
    let list = ITEMS.get();
    let count = list.len().max(1);
    let step = 2.0 * PI / count as f64;
    SetBkMode(dc, TRANSPARENT as _);

    // Layered outer rim: a dark edge, a fine metallic ring, then the coloured wheel.
    disc(dc, 0x00070B13, R, None);
    disc(dc, 0x00414D60, R - 4, None);
    disc(dc, 0x00131B2A, R - 8, None);

    for (i, (icon, label, base)) in list.iter().enumerate() {
        let a = -PI / 2.0 + step * i as f64;
        let hot = i == SEL.get() && enabled(i);
        let active = enabled(i);
        let outer = R - 13 + GROW.get()[i];

        // Disabled actions retain their own identity colour, but are deliberately subdued.
        let mix = |a: u32, b: u32, n: u32| (a * (100 - n) + b * n) / 100;
        let target = if active { *base } else { 0x00343D4D };
        let fade = if active { 0 } else { 48 };
        let mut color = 0;
        for shift in [0, 8, 16] {
            let v = mix((*base >> shift) & 255, (target >> shift) & 255, fade);
            color |= v << shift;
        }
        if hot {
            for shift in [0, 8, 16] {
                let v = mix((color >> shift) & 255, 255, 22);
                color = (color & !(255 << shift)) | (v << shift);
            }
        }

        // Concentric pie slices create a soft radial gradient without a heavy UI framework.
        for ring in 0..14u32 {
            let lift = if hot { 34 } else { 19 };
            let factor = lift * (14 - ring) / 14;
            let mut shade = 0;
            for shift in [0, 8, 16] {
                let v = (((color >> shift) & 255) + factor).min(255);
                shade |= v << shift;
            }
            disc(dc, shade, outer - ring as i32 * 9, Some((a, a + step)));
        }

        // A subtle inner edge gives each sector a crisp, consistent boundary.
        let m = a + step / 2.0;
        let (x, y) = (R + (151.0 * m.cos()) as i32, R + (151.0 * m.sin()) as i32);
        SetTextColor(dc, if active { 0x00FFFFFF } else { 0x00AAB3C2 });
        text(dc, icon, x, y - 22, 64, 34, 25);
        text(dc, label, x, y + 19, 104, 42, 14);
    }

    // Segment dividers run from the hub to the rim; draw them after the fills.
    let pen = CreatePen(PS_SOLID, 2, 0x00313B4C);
    let old_pen = SelectObject(dc, pen);
    for i in 0..count {
        let a = -PI / 2.0 + step * i as f64;
        let x1 = R + (68.0 * a.cos()) as i32;
        let y1 = R + (68.0 * a.sin()) as i32;
        let x2 = R + ((R - 15) as f64 * a.cos()) as i32;
        let y2 = R + ((R - 15) as f64 * a.sin()) as i32;
        let mut old = POINT { x: 0, y: 0 };
        MoveToEx(dc, x1, y1, &mut old);
        LineTo(dc, x2, y2);
    }
    SelectObject(dc, old_pen);
    DeleteObject(pen);

    // Premium centre hub with a fine accent ring and compact status treatment.
    disc(dc, 0x005A6A83, 72, None);
    disc(dc, 0x00101828, 68, None);
    SetTextColor(dc, 0x00FFFFFF);
    text(dc, "\u{E72E}", R, R - 27, 60, 32, 27);
    text(dc, "ChanduLocker", R, R + 7, 150, 28, 19);
    let status = if list.len() == 8 && MASK.get() & 2 != 0 { "LOCKED" } else { "FOLDER ACTIONS" };
    SetTextColor(dc, 0x00AFC4E8);
    text(dc, status, R, R + 34, 144, 20, 10);
}
fn hit(l: LPARAM) -> Option<usize> {
    let (x, y) = (((l & 0xFFFF) as i16 as i32 - R) as f64, (((l >> 16) & 0xFFFF) as i16 as i32 - R) as f64);
    let d = x.hypot(y);
    let a = (y.atan2(x) + PI / 2.0).rem_euclid(2.0 * PI);
    (d > 68.0 && d < (R - 8) as f64).then(|| ((a / (2.0 * PI) * ITEMS.get().len() as f64) as usize).min(ITEMS.get().len() - 1))
}
unsafe extern "system" fn menu_proc(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let choose = |i: usize| unsafe { if i < ITEMS.get().len() && !enabled(i) { return; } PostMessageW(h, WM_APP, i, 0); };
    let select = |i: usize| unsafe { if SEL.get() != i && enabled(i) { SEL.set(i); SetTimer(h, 1, 15, None); } };
    match m {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(h, &mut ps);
            let mem = CreateCompatibleDC(dc);
            let bmp = CreateCompatibleBitmap(dc, 2 * R, 2 * R);
            let old = SelectObject(mem, bmp);
            draw(mem);
            BitBlt(dc, 0, 0, 2 * R, 2 * R, mem, 0, 0, SRCCOPY);
            SelectObject(mem, old); DeleteObject(bmp); DeleteDC(mem);
            EndPaint(h, &ps);
        }
        WM_PRINTCLIENT => draw(wp as HDC),
        WM_ERASEBKGND => return 1,
        WM_TIMER => { // ease the hovered segment outwards
            let mut g = GROW.get();
            let mut moving = false;
            for (i, v) in g.iter_mut().enumerate() {
                let goal = if i == SEL.get() { 10 } else { 0 };
                if *v != goal { *v += if goal > *v { 2 } else { -2 }; moving = true; }
            }
            GROW.set(g);
            if moving { InvalidateRect(h, null(), 0); } else { KillTimer(h, 1); }
        }
        WM_MOUSEMOVE => if let Some(i) = hit(l) { select(i) },
        WM_LBUTTONUP => if let Some(i) = hit(l) { choose(i) },
        WM_KEYDOWN => {
            let (n, i) = (ITEMS.get().len(), SEL.get());
            let step = |d: usize| (1..=n).map(|k| (i + k * d) % n).find(|&j| enabled(j)).unwrap_or(i);
            match wp as u16 {
                VK_ESCAPE => choose(n),
                VK_RETURN | VK_SPACE => choose(i),
                VK_RIGHT | VK_DOWN | VK_TAB => select(step(1)),
                VK_LEFT | VK_UP => select(step(n - 1)),
                _ => {}
            }
        }
        WM_CLOSE => choose(ITEMS.get().len()),
        _ => return DefWindowProcW(h, m, wp, l),
    }
    0
}
unsafe fn window(class: &str, proc_: WNDPROC, title: &str, ex: u32, style: u32, x: i32, y: i32, cx: i32, cy: i32) -> HWND {
    let inst = GetModuleHandleW(null());
    let name = w(class);
    let mut c: WNDCLASSW = std::mem::zeroed();
    c.lpfnWndProc = proc_; c.style = if class == "ChanduWheel" { CS_DROPSHADOW } else { 0 }; c.hInstance = inst; c.lpszClassName = name.as_ptr();
    c.hCursor = LoadCursorW(std::mem::zeroed(), IDC_ARROW);
    c.hbrBackground = (COLOR_BTNFACE + 1) as usize as _;
    RegisterClassW(&c);
    CreateWindowExW(ex, name.as_ptr(), w(title).as_ptr(), style, x, y, cx, cy, std::mem::zeroed(), std::mem::zeroed(), inst, null())
}
/// Shows the wheel at the cursor and returns the chosen index.
unsafe fn wheel(items: &'static [Item], mask: u32) -> Option<usize> {
    ITEMS.set(items);
    MASK.set(mask);
    GROW.set([0; 8]);
    SEL.set(mask.trailing_zeros() as usize);
    let mut p = POINT { x: 0, y: 0 };
    GetCursorPos(&mut p);
    let max = |v: i32, m: i32| (v - R).clamp(0, (GetSystemMetrics(m) - 2 * R).max(0));
    let h = window("ChanduWheel", Some(menu_proc), "ChanduLocker", WS_EX_TOPMOST, WS_POPUP, max(p.x, SM_CXSCREEN), max(p.y, SM_CYSCREEN), 2 * R, 2 * R);
    SetWindowRgn(h, CreateEllipticRgn(0, 0, 2 * R + 1, 2 * R + 1), 1);
    AnimateWindow(h, 140, AW_BLEND);
    ShowWindow(h, SW_SHOW);
    SetForegroundWindow(h);
    SetFocus(h);
    let mut m: MSG = std::mem::zeroed();
    let mut out = None;
    while GetMessageW(&mut m, std::mem::zeroed(), 0, 0) > 0 {
        if m.message == WM_APP { if m.wParam < items.len() { out = Some(m.wParam); } break; }
        DispatchMessageW(&m);
    }
    AnimateWindow(h, 100, AW_BLEND | AW_HIDE);
    DestroyWindow(h);
    out
}
unsafe extern "system" fn ask_proc(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_COMMAND if wp & 0xFFFF == 1 => { PostMessageW(h, WM_APP, 1, 0); 0 }
        WM_CLOSE => { PostMessageW(h, WM_APP, 0, 0); 0 }
        _ => DefWindowProcW(h, m, wp, l),
    }
}
/// Small native input box. Enter confirms, Esc cancels.
fn ask(label: &str, initial: &str, password: bool) -> Option<Zeroizing<String>> {
    unsafe {
        let (x, y) = ((GetSystemMetrics(SM_CXSCREEN) - 580) / 2, (GetSystemMetrics(SM_CYSCREEN) - 190) / 2);
        let h = window("ChanduAsk", Some(ask_proc), "ChanduLocker", WS_EX_TOPMOST, WS_CAPTION | WS_SYSMENU | WS_VISIBLE, x, y, 580, 190);
        let child = |class: &str, t: &str, style: u32, y: i32, x: i32, cx: i32, ch: i32, id: usize| {
            let c = CreateWindowExW(0, w(class).as_ptr(), w(t).as_ptr(), WS_CHILD | WS_VISIBLE | style, x, y, cx, ch, h, id as _, std::mem::zeroed(), null());
            SendMessageW(c, WM_SETFONT, GetStockObject(DEFAULT_GUI_FONT) as usize, 1);
            c
        };
        child("STATIC", label, 0, 12, 14, 535, 40, 0);
        let edit = child("EDIT", initial, WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32 | if password { ES_PASSWORD as u32 } else { ES_READONLY as u32 * (!initial.is_empty()) as u32 }, 58, 14, 535, 26, 2);
        child("BUTTON", "OK", WS_TABSTOP | BS_DEFPUSHBUTTON as u32, 100, 459, 90, 30, 1);
        SetForegroundWindow(h);
        SetFocus(edit);
        let mut m: MSG = std::mem::zeroed();
        let mut ok = false;
        while GetMessageW(&mut m, std::mem::zeroed(), 0, 0) > 0 {
            if m.message == WM_APP { ok = m.wParam == 1; break; }
            if m.message == WM_KEYDOWN && m.wParam == VK_RETURN as usize { ok = true; break; }
            if m.message == WM_KEYDOWN && m.wParam == VK_ESCAPE as usize { break; }
            if IsDialogMessageW(h, &m) == 0 { TranslateMessage(&m); DispatchMessageW(&m); }
        }
        let mut buf = Zeroizing::new([0u16; 256]);
        let n = GetWindowTextW(edit, buf.as_mut_ptr(), 256) as usize;
        SetWindowTextW(edit, w("").as_ptr());
        DestroyWindow(h);
        ok.then(|| Zeroizing::new(String::from_utf16_lossy(&buf[..n])))
    }
}
fn new_password() -> Option<Zeroizing<String>> {
    loop {
        let a = ask("New password (at least 8 characters):", "", true)?;
        if a.chars().count() < 8 { msg("Use at least 8 characters.", MB_ICONWARNING); continue; }
        if *ask("Type the new password again:", "", true)? == *a { return Some(a); }
        msg("Passwords do not match.", MB_ICONWARNING);
    }
}
/// Refuses drive roots, system folders and anything containing them or this program.
fn protected(p: &Path) -> bool {
    let real = |v: &str| std::env::var_os(v).and_then(|x| std::fs::canonicalize(x).ok());
    let system = ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData", "APPDATA", "LOCALAPPDATA"];
    p.parent().is_none()
        || system.iter().filter_map(|v| real(v)).any(|s| s.starts_with(p) || (p.starts_with(&s) && !p.starts_with(std::env::temp_dir().canonicalize().unwrap_or_default())))
        || real("USERPROFILE").is_some_and(|u| u.starts_with(p))
        || std::env::current_exe().and_then(std::fs::canonicalize).map_or(true, |e| e.starts_with(p))
}
fn data() -> PathBuf {
    let d = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("ChanduLocker");
    let _ = std::fs::create_dir_all(d.join("folders"));
    d
}
fn minutes() -> u32 { std::fs::read_to_string(data().join("minutes")).ok().and_then(|s| s.parse().ok()).unwrap_or(5) }
/// Protected-folder record: the wrapped-key header (no plaintext keys) and the path.
fn record(dir: &Path) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    dir.to_string_lossy().to_lowercase().hash(&mut h);
    data().join("folders").join(format!("{:016x}", h.finish()))
}
fn remember(dir: &Path, head: &[u8]) -> Res<()> {
    std::fs::write(record(dir), [head, dir.to_string_lossy().as_bytes()].concat()).map_err(|e| format!("Cannot save folder record: {e}"))
}
fn saved(file: &Path) -> Option<([u8; HEAD], PathBuf)> {
    let b = std::fs::read(file).ok()?;
    Some((b.get(..HEAD)?.try_into().ok()?, PathBuf::from(String::from_utf8(b[HEAD..].to_vec()).ok()?)))
}
fn relock_prompt(dir: &Path, head: [u8; HEAD]) -> Option<Res<()>> {
    let p = ask(&format!("Password to lock {}", dir.display()), "", true)?;
    Some(session(head, Secret::Password(&p)).and_then(|s| seal(dir, &s)))
}
fn quick_lock() {
    win::lock_all(); // running temporary sessions lock themselves
    let mut failed = Vec::new();
    for e in std::fs::read_dir(data().join("folders")).into_iter().flatten().flatten() {
        let Some((head, dir)) = saved(&e.path()) else { continue };
        if !dir.is_dir() || is_locked(&dir) || win::guard(&dir.join("*session")).is_none() { continue; }
        match relock_prompt(&dir, head) {
            Some(Ok(())) => {}
            Some(Err(x)) => failed.push(format!("{}: {x}", dir.display())),
            None => failed.push(format!("{}: skipped, still unlocked", dir.display())),
        }
    }
    if failed.is_empty() { msg("Quick lock finished. Temporary folders with files in use lock once they are closed.", MB_ICONINFORMATION); }
    else { msg(&failed.join("\n"), MB_ICONWARNING); }
}
fn temporary(dir: &Path, s: Session) {
    let Some(_alive) = win::guard(&dir.join("*session")) else { return };
    let m = minutes();
    msg(&format!("Temporarily unlocked.\nLocks on Quick lock{}.\nSigning out or shutting down first leaves it unlocked until you run Quick lock.",
        if m == 0 { String::new() } else { format!(" or after {m} min without file changes") }), MB_ICONINFORMATION);
    let mut retry = None; // after a blocked attempt, try again after 1 quiet minute
    while win::wait_idle(dir, retry.unwrap_or_else(minutes)) {
        if !record(dir).exists() || is_locked(dir) { return; }
        match seal(dir, &s) {
            Ok(()) => return,
            Err(e) if e.starts_with("In use") || e.starts_with("Another") || e.starts_with("Folder changed") => retry = Some(1),
            Err(e) => { msg(&format!("Auto-lock failed, folder may be unlocked:\n{e}"), MB_ICONERROR); return; }
        }
    }
    msg("Stopped watching the folder. It is still unlocked.", MB_ICONWARNING);
}
fn auto_lock() {
    if let Some(i) = unsafe { wheel(TIMES, 31) } {
        let ok = std::fs::write(data().join("minutes"), [1, 5, 10, 30, 0][i].to_string()).is_ok();
        msg(if ok { "Auto-lock time saved." } else { "Could not save." }, MB_ICONINFORMATION);
    }
}
fn settings() {
    match unsafe { wheel(SETTINGS, 7) } {
        Some(0) => auto_lock(),
        Some(1) => {
            let on = msg("Run Quick lock at sign-in, to relock folders left unlocked?\n\nYes = on, No = off", MB_YESNOCANCEL | MB_ICONQUESTION);
            if on != IDYES && on != IDNO { return; }
            let run = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
            let mut c = std::process::Command::new("reg");
            if on == IDYES {
                let exe = std::env::current_exe().unwrap_or_default();
                c.args(["add", run, "/v", "ChanduLocker", "/f", "/d", &format!("\"{}\" --quicklock", exe.display())]);
            } else { c.args(["delete", run, "/v", "ChanduLocker", "/f"]); }
            use std::os::windows::process::CommandExt;
            let ok = c.creation_flags(0x0800_0000).status().is_ok_and(|s| s.success());
            msg(if ok { "Saved." } else { "Nothing changed." }, MB_ICONINFORMATION);
        }
        Some(2) => { msg(&format!("ChanduLocker {}\nAES-256-GCM, Argon2id.\nAuto-lock: {} min (0 = off).\n\nThe recovery key is shown once at first lock. Without it and the password, data cannot be recovered.", env!("CARGO_PKG_VERSION"), minutes()), MB_ICONINFORMATION); }
        _ => {}
    }
}
fn act(dir: &Path, choice: usize) -> Option<Res<&'static str>> {
    let known = saved(&record(dir)).map(|r| r.0);
    match choice {
        0 => {
            if let Some(head) = known { return relock_prompt(dir, head).map(|r| r.map(|_| "Folder locked.")); }
            let pw = new_password()?;
            let key = match new_recovery_key() { Ok(k) => Zeroizing::new(k), Err(e) => return Some(Err(e)) };
            ask("RECOVERY KEY: copy it and store it OUTSIDE this folder. It is shown only once.", &key, false)?;
            if msg("Have you saved the recovery key?\nClose open files. Custom permissions and the download mark are not kept.\n\nYes = lock now.", MB_YESNO | MB_ICONWARNING) != IDYES { return None; }
            Some(lock(dir, &pw, &key).map(|_| "Folder locked."))
        }
        4 => { quick_lock(); None }
        6 => { auto_lock(); None }
        7 => { settings(); None }
        5 if !is_locked(dir) => Some(std::fs::remove_file(record(dir)).map(|_| "Protection removed. The folder stays unlocked.").map_err(|e| e.to_string())),
        _ => {
            let (recovery, action) = if choice == 3 { (true, [2, 5][unsafe { wheel(RECOVER, 3) }?]) } else { (false, choice) };
            let s = ask(if recovery { "Recovery key:" } else { "Password:" }, "", !recovery)?;
            let secret = if recovery { Secret::Recovery(&s) } else { Secret::Password(&s) };
            match action {
                2 => { let new = new_password()?; Some(change_password(dir, secret, &new).and_then(|_| {
                    if known.is_some() { let _ = std::fs::remove_file(record(dir)); }
                    Ok("Password changed. The folder stays locked.") })) }
                1 => {
                    // record first, so an interrupted unlock can still be relocked
                    let r = std::fs::File::open(dir.join(VAULT)).map_err(|e| e.to_string()).and_then(|mut f| {
                        let mut head = [0; HEAD];
                        std::io::Read::read_exact(&mut f, &mut head).map_err(|e| e.to_string())?;
                        session(head, secret)?;
                        remember(dir, &head)?;
                        unlock(dir, secret)
                    });
                    match r { Ok(s) => { temporary(dir, s); None } Err(e) => Some(Err(e)) }
                }
                _ => Some(unlock(dir, secret).map(|_| { let _ = std::fs::remove_file(record(dir)); "Permanently unlocked and verified." })),
            }
        }
    }
}
pub fn run() {
    unsafe { SetProcessDPIAware(); }
    let Some(arg) = std::env::args_os().nth(1) else { settings(); return; };
    if arg == "--quicklock" { quick_lock(); return; }
    let dir = match std::fs::canonicalize(arg) { Ok(d) if d.is_dir() => d, _ => { msg("That folder cannot be opened.", MB_ICONERROR); return; } };
    if protected(&dir) { msg("This is a system, profile or drive-root folder and cannot be locked.", MB_ICONERROR); return; }
    let mask = if is_locked(&dir) { 0b1111_1110 } else if record(&dir).exists() { 0b1111_0001 } else { 0b1101_0001 };
    // optional second argument: open an action directly (for file-manager buttons)
    const ACTIONS: [&str; 8] = ["lock", "unlock", "password", "recovery", "quick", "permanent", "autolock", "settings"];
    let choice = match std::env::args().nth(2) {
        Some(a) => match ACTIONS.iter().position(|x| *x == a) {
            Some(i) if mask >> i & 1 == 1 => i,
            _ => { msg("That action is not available for this folder.", MB_ICONWARNING); return; }
        },
        None => match unsafe { wheel(MAIN, mask) } { Some(i) => i, None => return },
    };
    match act(&dir, choice) {
        Some(Ok(m)) => { msg(m, MB_ICONINFORMATION); }
        Some(Err(e)) => { msg(&e, MB_ICONERROR); }
        None => {}
    }
}
