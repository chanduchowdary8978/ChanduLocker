//! Windows file-system calls. The other branch only lets the engine build elsewhere.
#[cfg(windows)]
pub use imp::*;
#[cfg(windows)]
mod imp {
    use std::{fs::{FileTimes, OpenOptions}, io, os::windows::{ffi::OsStrExt, fs::{FileTimesExt, MetadataExt, OpenOptionsExt}}, path::Path, time::{Duration, UNIX_EPOCH}};
    use windows_sys::Win32::{Foundation::*, Storage::FileSystem::*, System::Threading::*};
    fn w(p: &Path) -> Vec<u16> { p.as_os_str().encode_wide().chain([0]).collect() }

    pub struct Guard(HANDLE);
    impl Drop for Guard { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }
    /// One operation per folder in a logon session; released automatically after a crash.
    pub fn guard(root: &Path) -> Option<Guard> {
        use std::hash::{Hash, Hasher};
        let mut s = std::collections::hash_map::DefaultHasher::new();
        root.to_string_lossy().to_lowercase().hash(&mut s);
        let name: Vec<u16> = format!("Local\\ChanduLocker-{:x}\0", s.finish()).encode_utf16().collect();
        unsafe {
            let h = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
            if h == 0 { return None; }
            let g = Guard(h);
            (GetLastError() != ERROR_ALREADY_EXISTS).then_some(g)
        }
    }
    /// Write-through rename. On failure the old destination is left as it was.
    pub fn commit(from: &Path, to: &Path, replace: bool) -> io::Result<()> {
        let flags = MOVEFILE_WRITE_THROUGH | if replace { MOVEFILE_REPLACE_EXISTING } else { 0 };
        for attempt in 0.. {
            if unsafe { MoveFileExW(w(from).as_ptr(), w(to).as_ptr(), flags) } != 0 { break; }
            let e = io::Error::last_os_error();
            // antivirus and indexers hold files briefly
            if attempt >= 20 || !matches!(e.raw_os_error(), Some(5 | 32)) { return Err(e); }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }
    pub fn free(dir: &Path) -> Option<u64> {
        let mut n = 0;
        (unsafe { GetDiskFreeSpaceExW(w(dir).as_ptr(), &mut n, std::ptr::null_mut(), std::ptr::null_mut()) } != 0).then_some(n)
    }
    pub fn extra_stream(p: &Path) -> bool {
        unsafe {
            let mut d: WIN32_FIND_STREAM_DATA = std::mem::zeroed();
            let out = &mut d as *mut WIN32_FIND_STREAM_DATA;
            let h = FindFirstStreamW(w(p).as_ptr(), FindStreamInfoStandard, out.cast(), 0);
            if h == INVALID_HANDLE_VALUE { return false; }
            let mut found = false;
            loop {
                let len = d.cStreamName.iter().position(|&c| c == 0).unwrap_or(0);
                let n = String::from_utf16_lossy(&d.cStreamName[..len]);
                found |= n != "::$DATA" && n != ":Zone.Identifier:$DATA";
                if FindNextStreamW(h, out.cast()) == 0 { break; }
            }
            FindClose(h);
            found
        }
    }
    pub fn idle(p: &Path) -> bool { OpenOptions::new().read(true).share_mode(0).open(p).is_ok() }
    fn event() -> HANDLE {
        let n: Vec<u16> = "Local\\ChanduLocker-lockall\0".encode_utf16().collect();
        unsafe { CreateEventW(std::ptr::null(), 1, 0, n.as_ptr()) }
    }
    pub fn lock_all() { unsafe { let e = event(); SetEvent(e); std::thread::sleep(Duration::from_millis(500)); ResetEvent(e); CloseHandle(e); } }
    /// Sleeps without polling. True: lock now (quick lock, or `minutes` without changes; 0 = never).
    pub fn wait_idle(dir: &Path, minutes: u32) -> bool {
        unsafe {
            let flags = FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_DIR_NAME | FILE_NOTIFY_CHANGE_SIZE | FILE_NOTIFY_CHANGE_LAST_WRITE;
            let h = [event(), FindFirstChangeNotificationW(w(dir).as_ptr(), 1, flags)];
            let ms = if minutes == 0 { u32::MAX } else { minutes * 60_000 };
            let lock = loop {
                match WaitForMultipleObjects(2, h.as_ptr(), 0, ms) {
                    WAIT_OBJECT_0 | WAIT_TIMEOUT => break true,
                    r if r == WAIT_OBJECT_0 + 1 => { FindNextChangeNotification(h[1]); }
                    _ => break false,
                }
            };
            FindCloseChangeNotification(h[1]);
            CloseHandle(h[0]);
            lock
        }
    }
    pub fn meta(p: &Path) -> io::Result<Vec<u8>> {
        let m = std::fs::metadata(p)?;
        Ok([&m.creation_time().to_le_bytes()[..], &m.last_write_time().to_le_bytes(), &m.file_attributes().to_le_bytes()].concat())
    }
    /// Empty metadata means a vault made by the first version.
    pub fn apply(p: &Path, m: &[u8]) -> io::Result<()> {
        if m.len() != 20 { return Ok(()); }
        let time = |i: usize| {
            let t = u64::from_le_bytes(m[i..i + 8].try_into().unwrap()).saturating_sub(116_444_736_000_000_000);
            UNIX_EPOCH + Duration::new(t / 10_000_000, (t % 10_000_000) as u32 * 100)
        };
        let f = OpenOptions::new().access_mode(FILE_WRITE_ATTRIBUTES).custom_flags(FILE_FLAG_BACKUP_SEMANTICS).open(p)?;
        f.set_times(FileTimes::new().set_created(time(0)).set_modified(time(8)))?;
        let a = u32::from_le_bytes(m[16..].try_into().unwrap()) & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_ARCHIVE | FILE_ATTRIBUTE_NOT_CONTENT_INDEXED);
        if unsafe { SetFileAttributesW(w(p).as_ptr(), if a == 0 { FILE_ATTRIBUTE_NORMAL } else { a }) } == 0 { return Err(io::Error::last_os_error()); }
        Ok(())
    }
}
#[cfg(not(windows))]
mod other {
    use std::{io, path::Path};
    pub struct Guard;
    pub fn guard(_: &Path) -> Option<Guard> { Some(Guard) }
    pub fn commit(a: &Path, b: &Path, _: bool) -> io::Result<()> { std::fs::rename(a, b) }
    pub fn free(_: &Path) -> Option<u64> { None }
    pub fn extra_stream(_: &Path) -> bool { false }
    pub fn idle(_: &Path) -> bool { true }
    pub fn meta(_: &Path) -> io::Result<Vec<u8>> { Ok(Vec::new()) }
    pub fn apply(_: &Path, _: &[u8]) -> io::Result<()> { Ok(()) }
}
#[cfg(not(windows))]
pub use other::*;
