//! Vault engine. Originals are removed only after the vault is read back and compared.
use aes_gcm::{aead::{Aead, Payload}, Aes256Gcm, KeyInit};
use std::{fs::{self, File, OpenOptions}, io::{self, Read, Write, Seek}, path::{Component, Path, PathBuf}, time::SystemTime};
use zeroize::Zeroizing;
pub mod win;

pub const VAULT: &str = ".chandu.vault";
const MAGIC: &[u8; 8] = b"CHANDU01";
const SLOT: usize = 16 + 12 + 48;
pub const HEAD: usize = 8 + 2 * SLOT;
const MAGIC2: &[u8; 8] = b"CHANDU02";
const CHUNK: usize = 1 << 20;
const END: u8 = 0; const DIR: u8 = 1; const FILE: u8 = 2; const DATA: u8 = 3; const EOF: u8 = 4; const META: u8 = 5;

pub type Res<T> = Result<T, String>;
fn at<T>(r: io::Result<T>, p: &Path) -> Res<T> { r.map_err(|e| format!("{}: {e}", p.display())) }
fn random<const N: usize>() -> Res<[u8; N]> { let mut b = [0; N]; getrandom::getrandom(&mut b).map_err(|e| e.to_string())?; Ok(b) }

pub fn new_recovery_key() -> Res<String> {
    let hex: String = random::<32>()?.iter().map(|b| format!("{b:02x}")).collect();
    Ok(hex.as_bytes().chunks(8).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join("-"))
}

/// Which credential the user typed.
#[derive(Clone, Copy)]
pub enum Secret<'a> { Password(&'a str), Recovery(&'a str) }

fn kek(secret: &str, salt: &[u8]) -> Res<Aes256Gcm> {
    let params = argon2::Params::new(64 * 1024, 3, 1, Some(32)).map_err(|e| e.to_string())?;
    let mut k = Zeroizing::new([0u8; 32]);
    argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params)
        .hash_password_into(secret.as_bytes(), salt, &mut *k).map_err(|e| e.to_string())?;
    Aes256Gcm::new_from_slice(&*k).map_err(|e| e.to_string())
}
fn wrap(secret: &str, dek: &[u8], label: &[u8]) -> Res<Vec<u8>> {
    let (salt, nonce) = (random::<16>()?, random::<12>()?);
    let ct = kek(secret, &salt)?.encrypt(&nonce.into(), Payload { msg: dek, aad: label }).map_err(|_| "Encryption failed")?;
    Ok([&salt[..], &nonce, &ct].concat())
}
fn normalize(k: &str) -> String { k.chars().filter(char::is_ascii_hexdigit).collect::<String>().to_ascii_lowercase() }
fn open_key(head: &[u8], s: Secret) -> Res<Zeroizing<Vec<u8>>> {
    let (slot, secret, label, err) = match s {
        Secret::Password(p) => (&head[8..8 + SLOT], p.to_string(), b"pw", "Wrong password (or damaged vault header)."),
        Secret::Recovery(k) => (&head[8 + SLOT..HEAD], normalize(k), b"rk", "Wrong recovery key (or damaged vault header)."),
    };
    let secret = Zeroizing::new(secret);
    kek(&secret, &slot[..16])?.decrypt(slot[16..28].into(), Payload { msg: &slot[28..], aad: label })
        .map(Zeroizing::new).map_err(|_| err.into())
}
fn read_head(f: &mut File) -> Res<[u8; HEAD]> {
    let mut h = [0; HEAD];
    f.read_exact(&mut h).map_err(|_| "Vault is truncated.")?;
    if &h[..8] != MAGIC && &h[..8] != MAGIC2 { return Err("Not a ChanduLocker vault.".into()); }
    Ok(h)
}
/// The DEK is new for every lock, so a record counter is a unique nonce.
fn nonce(n: u64) -> [u8; 12] { let mut x = [0; 12]; x[..8].copy_from_slice(&n.to_le_bytes()); x }

/// Opens for reading; on Windows, refuses files another program has open for writing.
fn open_src(p: &Path) -> Res<File> {
    let mut o = OpenOptions::new();
    o.read(true);
    #[cfg(windows)] { use std::os::windows::fs::OpenOptionsExt; o.share_mode(1); }
    at(o.open(p), p)
}
fn guard(root: &Path) -> Res<win::Guard> { win::guard(root).ok_or_else(|| "Another ChanduLocker operation is running. Wait for it to finish.".into()) }
/// Random, collision-resistant temporary path. Always opened with create_new.
fn temp(dir: &Path, ext: &str) -> Res<PathBuf> {
    let id: String = random::<16>()?.iter().map(|b| format!("{b:02x}")).collect();
    Ok(dir.join(format!(".chandu-{id}.{ext}")))
}
fn is_temp(name: &str, ext: &str) -> bool {
    name.strip_prefix(".chandu-").and_then(|n| n.strip_suffix(ext)).and_then(|n| n.strip_suffix('.'))
        .is_some_and(|n| n.len() == 32 && n.bytes().all(|b| b.is_ascii_hexdigit()))
}
fn create(p: &Path) -> Res<File> { at(OpenOptions::new().write(true).create_new(true).open(p), p) }
fn space(dir: &Path, need: u64) -> Res<()> {
    match win::free(dir) { Some(f) if f < need + need / 100 + (1 << 20) => Err("Not enough free disk space. Nothing was changed.".into()), _ => Ok(()) }
}
/// Removes leftovers of an interrupted run: our random names only.
fn sweep(dir: &Path, ext: &str) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let Ok(t) = e.file_type() else { continue };
        let name = e.file_name();
        if t.is_dir() { if ext == "part" { sweep(&e.path(), ext); } }
        else if t.is_file() && name.to_str().is_some_and(|n| is_temp(n, ext)) {
            let mut m = [0; 8];
            let ours = ext == "part" || File::open(e.path()).and_then(|mut f| f.read_exact(&mut m)).is_ok() && &m == MAGIC;
            if ours { let _ = fs::remove_file(e.path()); }
        }
    }
}

pub fn is_locked(root: &Path) -> bool { root.join(VAULT).is_file() }

/// Sorted (relative path, is_dir).
fn scan(root: &Path, rel: &str, out: &mut Vec<(String, bool)>) -> Res<()> {
    let dir = root.join(rel);
    for e in at(fs::read_dir(&dir), &dir)? {
        let e = at(e, &dir)?;
        let p = e.path();
        let name = e.file_name().into_string().map_err(|_| format!("Unsupported file name: {}", p.display()))?;
        if rel.is_empty() && name == VAULT { continue; }
        let m = at(fs::symlink_metadata(&p), &p)?;
        #[cfg(windows)] let link = { use std::os::windows::fs::MetadataExt; m.file_attributes() & 0x400 != 0 };
        #[cfg(not(windows))] let link = m.file_type().is_symlink();
        if link { return Err(format!("Links and cloud placeholders are not supported: {}", p.display())); }
        if !m.is_dir() && (!m.is_file() || m.permissions().readonly()) {
            return Err(format!("Cannot lock (read-only or special file): {}", p.display()));
        }
        if win::extra_stream(&p) { return Err(format!("Has alternate data streams, which would be lost: {}", p.display())); }
        let r = if rel.is_empty() { name } else { format!("{rel}/{name}") };
        out.push((r.clone(), m.is_dir()));
        if m.is_dir() { scan(root, &r, out)?; }
    }
    out.sort();
    Ok(())
}
fn safe(root: &Path, rel: &[u8]) -> Res<PathBuf> {
    let r = std::str::from_utf8(rel).map_err(|_| "Bad path in vault")?;
    if !Path::new(r).components().all(|c| matches!(c, Component::Normal(_))) { return Err("Unsafe path in vault".into()); }
    Ok(root.join(r))
}
/// Reads up to CHUNK bytes; short only at end of file.
fn fill(f: &mut File, buf: &mut [u8]) -> io::Result<usize> {
    let mut n = 0;
    while n < buf.len() { let k = f.read(&mut buf[n..])?; if k == 0 { break; } n += k; }
    Ok(n)
}

/// Authenticates every record in order and requires a clean end.
fn walk(vault: &Path, dek: &[u8], mut visit: impl FnMut(u8, &[u8]) -> Res<()>) -> Res<()> {
    let mut f = at(File::open(vault), vault)?;
    let head = read_head(&mut f)?;
    // Version 2 has a fresh body key per seal, so relocking never reuses a nonce.
    let mut key = Zeroizing::new(dek.to_vec());
    if &head[..8] == MAGIC2 {
        let mut s = [0; 60];
        f.read_exact(&mut s).map_err(|_| "Vault is truncated.")?;
        key = Zeroizing::new(Aes256Gcm::new_from_slice(dek).map_err(|_| "Bad key")?
            .decrypt(s[..12].into(), &s[12..]).map_err(|_| "Vault is corrupted.")?);
    }
    let c = Aes256Gcm::new_from_slice(&key).map_err(|_| "Bad key")?;
    let bad = "Vault is corrupted or truncated. Nothing was removed.";
    for n in 0u64.. {
        let mut len = [0; 4];
        f.read_exact(&mut len).map_err(|_| bad)?;
        let len = u32::from_le_bytes(len) as usize;
        if len > CHUNK + 64 { return Err(bad.into()); }
        let mut ct = vec![0; len];
        f.read_exact(&mut ct).map_err(|_| bad)?;
        let p = Zeroizing::new(c.decrypt(&nonce(n).into(), &ct[..]).map_err(|_| bad)?);
        let (&tag, data) = p.split_first().ok_or(bad)?;
        if tag == END { break; }
        visit(tag, data)?;
    }
    if at(f.read(&mut [0]), vault)? != 0 { return Err(bad.into()); }
    Ok(())
}
/// Compares the whole vault with the files on disk, byte for byte.
fn verify(root: &Path, vault: &Path, dek: &[u8]) -> Res<Vec<(String, bool)>> {
    let mut seen = Vec::new();
    let mut cur: Option<(File, PathBuf)> = None;
    let mut buf = Zeroizing::new(vec![0; CHUNK]);
    let differs = |p: &Path| format!("Verification failed (file changed?): {}", p.display());
    walk(vault, dek, |tag, d| {
        match tag {
            DIR | FILE => {
                let p = safe(root, d)?;
                seen.push((String::from_utf8_lossy(d).into_owned(), tag == DIR));
                if tag == FILE { cur = Some((open_src(&p)?, p)); } else if !p.is_dir() { return Err(differs(&p)); }
            }
            DATA => {
                let (f, p) = cur.as_mut().ok_or("Bad vault")?;
                if d.len() > CHUNK || f.read_exact(&mut buf[..d.len()]).is_err() || &buf[..d.len()] != d { return Err(differs(p)); }
            }
            EOF => {
                let (mut f, p) = cur.take().ok_or("Bad vault")?;
                if at(f.read(&mut [0]), &p)? != 0 { return Err(differs(&p)); }
            }
            META => {}
            _ => return Err("Unknown vault record".into()),
        }
        Ok(())
    })?;
    Ok(seen)
}

fn stamp(p: &Path) -> Option<(u64, SystemTime)> { let m = fs::metadata(p).ok()?; Some((m.len(), m.modified().ok()?)) }

/// Key material of an unlocked folder. Held in memory only.
pub struct Session { pub head: [u8; HEAD], dek: Zeroizing<Vec<u8>> }
pub fn session(head: [u8; HEAD], secret: Secret) -> Res<Session> { Ok(Session { dek: open_key(&head, secret)?, head }) }

pub fn lock(root: &Path, password: &str, recovery: &str) -> Res<()> {
    if password.chars().count() < 8 { return Err("Use at least 8 characters.".into()); }
    let rk = Zeroizing::new(normalize(recovery));
    if rk.len() != 64 { return Err("Invalid recovery key.".into()); }
    let dek = Zeroizing::new(random::<32>()?.to_vec());
    let head = [MAGIC2.to_vec(), wrap(password, &dek, b"pw")?, wrap(&rk, &dek, b"rk")?].concat();
    seal(root, &Session { head: head.try_into().map_err(|_| "Bad header")?, dek })
}
/// Encrypts the folder. Also used to relock with the same password and recovery key.
pub fn seal(root: &Path, s: &Session) -> Res<()> {
    let _g = guard(root)?;
    let (vault, tmp) = (root.join(VAULT), temp(root, "tmp")?);
    if vault.exists() { return Err("Folder is already locked.".into()); }
    sweep(root, "tmp");
    let mut list = Vec::new();
    scan(root, "", &mut list)?;
    if let Some(f) = list.iter().find(|e| !e.1 && !win::idle(&root.join(&e.0))) { return Err(format!("In use: {}", f.0)); }
    space(root, list.iter().filter(|e| !e.1).filter_map(|e| stamp(&root.join(&e.0))).map(|s| s.0).sum())?;
    let dek = &s.dek;
    let mut stamps = Vec::new();
    let done = (|| -> Res<()> {
        let mut out = create(&tmp)?;
        let mut head = s.head;
        head[..8].copy_from_slice(MAGIC2);
        let (key, iv) = (Zeroizing::new(random::<32>()?), random::<12>()?);
        let wrapped = Aes256Gcm::new_from_slice(dek).map_err(|_| "Bad key")?.encrypt(&iv.into(), &key[..]).map_err(|_| "Encryption failed")?;
        at(out.write_all(&[&head[..], &iv, &wrapped].concat()), &tmp)?;
        let c = Aes256Gcm::new_from_slice(&*key).map_err(|_| "Bad key")?;
        let mut n = 0u64;
        let mut put = |tag: u8, d: &[u8]| -> Res<()> {
            let p = Zeroizing::new([&[tag][..], d].concat());
            let ct = c.encrypt(&nonce(n).into(), &p[..]).map_err(|_| "Encryption failed")?;
            n += 1;
            at(out.write_all(&(ct.len() as u32).to_le_bytes()).and_then(|_| out.write_all(&ct)), &tmp)
        };
        let mut buf = Zeroizing::new(vec![0; CHUNK]);
        for (rel, is_dir) in &list {
            if *is_dir {
                let p = root.join(rel);
                put(DIR, rel.as_bytes())?;
                put(META, &at(win::meta(&p), &p)?)?;
                continue;
            }
            let p = root.join(rel);
            let mut f = open_src(&p)?;
            stamps.push((p.clone(), stamp(&p)));
            put(FILE, rel.as_bytes())?;
            put(META, &at(win::meta(&p), &p)?)?;
            loop { let k = at(fill(&mut f, &mut buf), &p)?; if k == 0 { break; } put(DATA, &buf[..k])?; }
            put(EOF, &[])?;
        }
        put(END, &[])?;
        at(out.sync_all(), &tmp)?;
        drop(out);
        let mut again = Vec::new();
        scan(root, "", &mut again)?;
        again.retain(|e| Some(e.0.as_str()) != tmp.file_name().and_then(|n| n.to_str()));
        if verify(root, &tmp, dek)? != list || again != list { return Err("Folder changed during locking. Try again.".into()); }
        at(win::commit(&tmp, &vault, false), &vault)
    })();
    if let Err(e) = done { let _ = fs::remove_file(&tmp); return Err(e); }
    let mut left = 0;
    for (p, s) in &stamps { if stamp(p) != *s || fs::remove_file(p).is_err() { left += 1; } }
    for (rel, is_dir) in list.iter().rev() { if *is_dir { let _ = fs::remove_dir(root.join(rel)); } }
    if left > 0 { return Err(format!("Vault created, but {left} original file(s) were in use or changed and are still UNPROTECTED. Close programs, choose Unlock, then lock again.")); }
    Ok(())
}

/// Permanent unlock. Safe to run again after an interruption.
pub fn unlock(root: &Path, secret: Secret) -> Res<Session> {
    let _g = guard(root)?;
    let vault = root.join(VAULT);
    let head = read_head(&mut at(File::open(&vault), &vault)?)?;
    let dek = open_key(&head, secret)?;
    walk(&vault, &dek, |_, _| Ok(()))?; // authenticate everything before writing plaintext
    sweep(root, "part");
    sweep(root, "tmp");
    space(root, stamp(&vault).map_or(0, |s| s.0))?;
    let mut cur: Option<(File, PathBuf, PathBuf)> = None;
    let (mut meta, mut dir, mut dirs) = (Vec::new(), None, Vec::new());
    walk(&vault, &dek, |tag, d| {
        match tag {
            DIR => { let p = safe(root, d)?; at(fs::create_dir_all(&p), &p)?; dir = Some(p); }
            META => if cur.is_some() { meta = d.to_vec(); } else if let Some(p) = dir.take() { dirs.push((p, d.to_vec())); },
            FILE => {
                let p = safe(root, d)?;
                let part = temp(p.parent().ok_or("Bad path in vault")?, "part")?;
                meta.clear();
                cur = Some((create(&part)?, part, p));
            }
            DATA => { let (f, part, _) = cur.as_mut().ok_or("Bad vault")?; at(f.write_all(d), part)?; }
            EOF => {
                let (f, part, p) = cur.take().ok_or("Bad vault")?;
                at(f.sync_all(), &part)?;
                drop(f);
                if p.exists() {
                    let same = same_file(&p, &part)?;
                    at(fs::remove_file(&part), &part)?;
                    if !same { return Err(format!("A different file already exists, move it and retry: {}", p.display())); }
                } else {
                    at(win::commit(&part, &p, false), &p)?;
                    at(win::apply(&p, &meta), &p)?;
                }
            }
            _ => return Err("Unknown vault record".into()),
        }
        Ok(())
    })?;
    verify(root, &vault, &dek)?;
    for (p, m) in dirs.iter().rev() { at(win::apply(p, m), p)?; }
    at(fs::remove_file(&vault), &vault)?;
    Ok(Session { head, dek })
}
fn same_file(a: &Path, b: &Path) -> Res<bool> {
    let (mut x, mut y) = (open_src(a)?, open_src(b)?);
    let (mut m, mut n) = (vec![0; CHUNK], vec![0; CHUNK]);
    loop {
        let k = at(fill(&mut x, &mut m), a)?;
        if k != at(fill(&mut y, &mut n), b)? || m[..k] != n[..k] { return Ok(false); }
        if k == 0 { return Ok(true); }
    }
}

/// Re-wraps the data key only; encrypted file data is copied unchanged.
pub fn change_password(root: &Path, secret: Secret, new: &str) -> Res<()> {
    let _g = guard(root)?;
    let (vault, tmp) = (root.join(VAULT), temp(root, "tmp")?);
    if new.chars().count() < 8 { return Err("Use at least 8 characters.".into()); }
    let mut f = at(File::open(&vault), &vault)?;
    let mut head = read_head(&mut f)?;
    let dek = open_key(&head, secret)?;
    sweep(root, "tmp");
    space(root, stamp(&vault).map_or(0, |s| s.0))?;
    head[8..8 + SLOT].copy_from_slice(&wrap(new, &dek, b"pw")?);
    let done = (|| -> Res<()> {
        let mut out = create(&tmp)?;
        at(out.write_all(&head), &tmp)?;
        at(f.seek(io::SeekFrom::Start(HEAD as u64)), &vault)?;
        at(io::copy(&mut f, &mut out), &tmp)?;
        at(out.sync_all(), &tmp)?;
        drop(out);
        walk(&tmp, &dek, |_, _| Ok(()))?;
        drop(f);
        at(win::commit(&tmp, &vault, true), &vault)
    })();
    if done.is_err() { let _ = fs::remove_file(&tmp); }
    done
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dir(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("chlk-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("sub/empty")).unwrap();
        fs::write(d.join("a.txt"), b"hello").unwrap();
        fs::write(d.join("sub/big.bin"), vec![7u8; CHUNK * 2 + 5]).unwrap();
        fs::write(d.join("zero"), b"").unwrap();
        d
    }
    const PW: Secret = Secret::Password("password-1");
    #[test] fn roundtrip_and_wrong_secrets() {
        let (d, k) = (dir("rt"), new_recovery_key().unwrap());
        lock(&d, "password-1", &k).unwrap();
        assert!(is_locked(&d) && !d.join("a.txt").exists() && !d.join("sub").exists());
        assert!(lock(&d, "password-1", &k).is_err());
        assert!(unlock(&d, Secret::Password("password-2")).is_err());
        assert!(unlock(&d, Secret::Recovery(&new_recovery_key().unwrap())).is_err());
        unlock(&d, PW).unwrap();
        assert_eq!(fs::read(d.join("a.txt")).unwrap(), b"hello");
        assert_eq!(fs::read(d.join("sub/big.bin")).unwrap(), vec![7u8; CHUNK * 2 + 5]);
        assert!(d.join("sub/empty").is_dir() && d.join("zero").exists() && !is_locked(&d));
    }
    #[test] fn password_change_and_recovery() {
        let (d, k) = (dir("pc"), new_recovery_key().unwrap());
        lock(&d, "password-1", &k).unwrap();
        let before = fs::read(d.join(VAULT)).unwrap();
        change_password(&d, PW, "password-2").unwrap();
        assert_eq!(before[HEAD..], fs::read(d.join(VAULT)).unwrap()[HEAD..]);
        assert!(unlock(&d, PW).is_err());
        change_password(&d, Secret::Recovery(&k), "password-3").unwrap();
        unlock(&d, Secret::Recovery(&k.to_uppercase())).unwrap();
        assert!(d.join("a.txt").exists());
    }
    #[test] fn relock_keeps_credentials() {
        let (d, k) = (dir("re"), new_recovery_key().unwrap());
        lock(&d, "password-1", &k).unwrap();
        let s = unlock(&d, PW).unwrap();
        seal(&d, &s).unwrap();
        unlock(&d, Secret::Recovery(&k)).unwrap();
        assert!(d.join("a.txt").exists());
    }
    #[test] fn corruption_and_truncation_keep_vault() {
        let d = dir("co");
        lock(&d, "password-1", &new_recovery_key().unwrap()).unwrap();
        let good = fs::read(d.join(VAULT)).unwrap();
        let mut flip = good.clone(); *flip.last_mut().unwrap() ^= 1;
        for bad in [flip, good[..good.len() - 30].to_vec()] {
            fs::write(d.join(VAULT), bad).unwrap();
            assert!(unlock(&d, PW).is_err());
            assert!(is_locked(&d) && !d.join("a.txt").exists());
        }
    }
    #[test] fn interrupted_states() {
        let d = dir("in");
        // user files with old reserved names must survive
        for n in [".chandu.tmp", ".chandu.busy", "zero.chlk-part"] { fs::write(d.join(n), b"mine").unwrap(); }
        lock(&d, "password-1", &new_recovery_key().unwrap()).unwrap();
        fs::write(d.join("a.txt"), b"other").unwrap();
        assert!(unlock(&d, PW).is_err());
        assert!(is_locked(&d));
        assert_eq!(fs::read(d.join("a.txt")).unwrap(), b"other");
        fs::write(d.join("a.txt"), b"hello").unwrap(); // leftover original
        let left = d.join(format!(".chandu-{}.part", "a".repeat(32)));
        fs::write(&left, b"junk").unwrap(); // crash mid-restore
        unlock(&d, PW).unwrap();
        assert!(!is_locked(&d) && !left.exists());
        for n in [".chandu.tmp", ".chandu.busy", "zero.chlk-part"] { assert_eq!(fs::read(d.join(n)).unwrap(), b"mine"); }
    }
}
