//! Windows 11 top-level menu entry. It only starts ChanduLocker.exe with the folder path.
#![cfg(windows)]
#![allow(non_snake_case)]
use std::{ffi::{c_void, OsString}, os::windows::ffi::OsStringExt, path::PathBuf};
use windows::{core::*, Win32::{Foundation::*, System::{Com::*, LibraryLoader::*}, UI::Shell::*}};

const CLSID: GUID = GUID::from_u128(0x7c1d2a9e_4b6f_4e53_9a0c_2f8d5b1e6a44);

fn exe() -> Result<PathBuf> {
    unsafe {
        let mut module = HMODULE::default();
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, PCWSTR(exe as *const () as *const u16), &mut module)?;
        let mut buf = vec![0u16; 32768];
        let n = GetModuleFileNameW(module, &mut buf) as usize;
        Ok(PathBuf::from(OsString::from_wide(&buf[..n])).with_file_name("ChanduLocker.exe"))
    }
}

#[implement(IExplorerCommand)]
struct Command;
impl IExplorerCommand_Impl for Command_Impl {
    fn GetTitle(&self, _: Option<&IShellItemArray>) -> Result<PWSTR> { unsafe { SHStrDupW(w!("ChanduLocker")) } }
    fn GetIcon(&self, _: Option<&IShellItemArray>) -> Result<PWSTR> {
        unsafe { SHStrDupW(&HSTRING::from(exe()?.as_os_str())) }
    }
    fn GetToolTip(&self, _: Option<&IShellItemArray>) -> Result<PWSTR> { Err(E_NOTIMPL.into()) }
    fn GetCanonicalName(&self) -> Result<GUID> { Ok(CLSID) }
    fn GetState(&self, items: Option<&IShellItemArray>, _: BOOL) -> Result<u32> {
        // one folder at a time
        let one = items.is_some_and(|i| unsafe { i.GetCount() }.is_ok_and(|n| n == 1));
        Ok(if one { ECS_ENABLED.0 as u32 } else { ECS_HIDDEN.0 as u32 })
    }
    fn Invoke(&self, items: Option<&IShellItemArray>, _: Option<&IBindCtx>) -> Result<()> {
        let items = items.ok_or(Error::from(E_INVALIDARG))?;
        let path = unsafe {
            let p = items.GetItemAt(0)?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let s = OsString::from_wide(p.as_wide());
            CoTaskMemFree(Some(p.0 as *const c_void));
            s
        };
        std::process::Command::new(exe()?).arg(path).spawn().map_err(|_| Error::from(E_FAIL))?;
        Ok(())
    }
    fn GetFlags(&self) -> Result<u32> { Ok(ECF_DEFAULT.0 as u32) }
    fn EnumSubCommands(&self) -> Result<IEnumExplorerCommand> { Err(E_NOTIMPL.into()) }
}

#[implement(IClassFactory)]
struct Factory;
impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(&self, outer: Option<&IUnknown>, iid: *const GUID, out: *mut *mut c_void) -> Result<()> {
        if outer.is_some() { return Err(CLASS_E_NOAGGREGATION.into()); }
        let c: IExplorerCommand = Command.into();
        unsafe { c.query(iid, out).ok() }
    }
    fn LockServer(&self, _: BOOL) -> Result<()> { Ok(()) }
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(clsid: *const GUID, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
    if clsid.is_null() || *clsid != CLSID { return CLASS_E_CLASSNOTAVAILABLE; }
    let f: IClassFactory = Factory.into();
    f.query(iid, out)
}
/// The surrogate process exits on its own, so the DLL is never unloaded early.
#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> HRESULT { S_FALSE }
