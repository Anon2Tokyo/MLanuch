use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;

use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Shutdown::LockWorkStation;
use windows_sys::Win32::System::Threading::GetCurrentProcess;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::model::{LaunchTarget, SystemAction};

const CF_UNICODETEXT: u32 = 13;

#[link(name = "kernel32")]
extern "system" {
    fn SetProcessWorkingSetSize(
        hprocess: HANDLE,
        dwminimumworkingsetsize: usize,
        dwmaximumworkingsetsize: usize,
    ) -> i32;
}

pub fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

/// Ask Windows to trim unused working set pages when hidden in background.
pub fn trim_working_set() {
    unsafe {
        let proc = GetCurrentProcess();
        SetProcessWorkingSetSize(proc, usize::MAX, usize::MAX);
    }
}

pub fn copy_text_to_clipboard(text: &str) {
    let wide = to_wide(text);
    let bytes_len = wide.len() * std::mem::size_of::<u16>();
    unsafe {
        if OpenClipboard(ptr::null_mut()) == 0 {
            return;
        }
        EmptyClipboard();
        let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes_len);
        if !hmem.is_null() {
            let dst = GlobalLock(hmem) as *mut u16;
            if !dst.is_null() {
                ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
                GlobalUnlock(hmem);
                SetClipboardData(CF_UNICODETEXT, hmem);
            }
        }
        CloseClipboard();
    }
}

pub fn shell_open(path: &str, args: Option<&str>) {
    let verb = to_wide("open");
    let file = to_wide(path);
    let params = args.map(to_wide);
    let params_ptr = params.as_ref().map_or(ptr::null(), |v| v.as_ptr());
    unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            params_ptr,
            ptr::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub enum ExecOutcome {
    Done,
    ReloadIndex,
    ExitApp,
}

pub fn execute_target(target: &LaunchTarget) -> ExecOutcome {
    match target {
        LaunchTarget::ShellPath { path, args } => {
            shell_open(path, args.as_deref());
            ExecOutcome::Done
        }
        LaunchTarget::CopyText(text) => {
            copy_text_to_clipboard(text);
            ExecOutcome::Done
        }
        LaunchTarget::Action(action) => match action {
            SystemAction::Lock => {
                unsafe {
                    LockWorkStation();
                }
                ExecOutcome::Done
            }
            SystemAction::Sleep => {
                shell_open("rundll32.exe", Some("powrprof.dll,SetSuspendState 0,1,0"));
                ExecOutcome::Done
            }
            SystemAction::Restart => {
                shell_open("shutdown.exe", Some("/r /t 0"));
                ExecOutcome::Done
            }
            SystemAction::Shutdown => {
                shell_open("shutdown.exe", Some("/s /t 0"));
                ExecOutcome::Done
            }
            SystemAction::Reload => ExecOutcome::ReloadIndex,
            SystemAction::Exit => ExecOutcome::ExitApp,
        },
    }
}
