use std::collections::HashMap;
use std::ptr;

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM,
};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE};
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect, InvalidateRect,
    RoundRect, SelectObject, SetBkColor, SetBkMode, SetTextColor, UpdateWindow, CLEARTYPE_QUALITY,
    CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT,
    DT_RIGHT, DT_SINGLELINE, DT_VCENTER, FF_DONTCARE, FW_NORMAL, FW_SEMIBOLD, HBRUSH, HFONT,
    OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, SetFocus, UnregisterHotKey, MOD_ALT, MOD_NOREPEAT, VK_DOWN, VK_ESCAPE,
    VK_RETURN, VK_TAB, VK_UP,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CallWindowProcW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos, GetMessageW, GetSystemMetrics,
    GetWindowLongPtrW, GetWindowTextLengthW, GetWindowTextW, IsWindowVisible, LoadCursorW,
    LoadIconW, MoveWindow, PostQuitMessage, RegisterClassW, SendMessageW, SetForegroundWindow,
    SetWindowLongPtrW, SetWindowTextW, ShowWindow, TrackPopupMenu, TranslateMessage,
    GWLP_USERDATA, GWLP_WNDPROC, IDC_ARROW, IDI_APPLICATION, MF_STRING, MSG, SM_CXSCREEN,
    SM_CYSCREEN, SW_HIDE, SW_SHOW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WA_INACTIVE, WM_ACTIVATE,
    WM_COMMAND, WM_CTLCOLOREDIT, WM_DESTROY, WM_ERASEBKGND, WM_HOTKEY, WM_KEYDOWN,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONUP, WM_SETFONT, WM_USER,
    WNDCLASSW, WS_CHILD, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

use crate::calc;
use crate::index;
use crate::model::{Entry, EntryKind, LaunchTarget};
use crate::search;
use crate::win_exec::{self, ExecOutcome, to_wide};

const HOTKEY_ID: i32 = 1;
const EDIT_ID: usize = 101;
const WM_TRAYICON: u32 = WM_USER + 10;
const TRAY_CMD_SHOW: usize = 2001;
const TRAY_CMD_RELOAD: usize = 2002;
const TRAY_CMD_EXIT: usize = 2003;

const EN_CHANGE: u16 = 0x0300;
const ES_LEFT: u32 = 0x0000;
const ES_AUTOHSCROLL: u32 = 0x0080;
const EM_SETSEL: u32 = 0x00B1;
const DWMWCP_ROUND: u32 = 2;

const MAX_RESULTS: usize = 8;
const WIN_WIDTH: i32 = 640;
const INPUT_BAR_H: i32 = 58;
const ROW_H: i32 = 48;
const BOTTOM_PAD: i32 = 10;

// Dark palette (COLORREF = 0x00BBGGRR)
const COL_BG: u32 = 0x0024201E;
const COL_INPUT_BG: u32 = 0x002C2826;
const COL_SEL_BG: u32 = 0x00463A32;
const COL_HOVER_BG: u32 = 0x00332D2A;
const COL_BORDER: u32 = 0x004A4440;
const COL_TEXT: u32 = 0x00F4F4F4;
const COL_SUBTEXT: u32 = 0x00A4A09C;
const COL_BADGE_APP: u32 = 0x00D89650;
const COL_BADGE_SET: u32 = 0x0066B87A;
const COL_BADGE_CMD: u32 = 0x006674E0;
const COL_BADGE_CALC: u32 = 0x004CC2E6;

type WndProcFn = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(
        lpmutexattributes: *const std::ffi::c_void,
        binitialowner: i32,
        lpname: *const u16,
    ) -> HANDLE;
}

struct AppState {
    hwnd: HWND,
    edit_hwnd: HWND,
    orig_edit_proc: Option<WndProcFn>,
    entries: Vec<Entry>,
    usage: HashMap<String, u32>,
    results: Vec<Entry>,
    selected: usize,
    hovered: Option<usize>,
    query: String,
    font_input: HFONT,
    font_title: HFONT,
    font_sub: HFONT,
    font_badge: HFONT,
    brush_input: HBRUSH,
}

impl AppState {
    fn new() -> Self {
        let entries = index::build_index();
        let usage = index::load_usage();
        let mut state = Self {
            hwnd: ptr::null_mut(),
            edit_hwnd: ptr::null_mut(),
            orig_edit_proc: None,
            entries,
            usage,
            results: Vec::with_capacity(MAX_RESULTS),
            selected: 0,
            hovered: None,
            query: String::new(),
            font_input: ptr::null_mut(),
            font_title: ptr::null_mut(),
            font_sub: ptr::null_mut(),
            font_badge: ptr::null_mut(),
            brush_input: ptr::null_mut(),
        };
        state.refresh_results();
        state
    }

    fn refresh_results(&mut self) {
        self.results.clear();
        let trimmed = self.query.trim();
        if let Some(expr) = trimmed.strip_prefix('=') {
            if let Some(ans) = calc::evaluate(expr) {
                self.results.push(Entry::new(
                    "calc:result",
                    format!("= {}", ans),
                    "按 Enter 复制计算结果到剪贴板",
                    "",
                    EntryKind::Calc,
                    LaunchTarget::CopyText(ans),
                ));
            }
        }
        let matched = search::search_entries(&self.entries, &self.usage, trimmed, MAX_RESULTS);
        for idx in matched {
            if self.results.len() >= MAX_RESULTS {
                break;
            }
            self.results.push(self.entries[idx].clone());
        }
        if self.selected >= self.results.len() {
            self.selected = 0;
        }
        self.hovered = None;
    }

    fn desired_height(&self) -> i32 {
        let rows = self.results.len().max(1) as i32;
        INPUT_BAR_H + rows * ROW_H + BOTTOM_PAD
    }

    fn resize_and_center(&self) {
        unsafe {
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let h = self.desired_height();
            let x = (sw - WIN_WIDTH) / 2;
            let y = (sh / 5).max(80);
            MoveWindow(self.hwnd, x, y, WIN_WIDTH, h, 1);
        }
    }

    fn show_launcher(&mut self) {
        self.query.clear();
        self.selected = 0;
        self.refresh_results();
        unsafe {
            let empty = to_wide("");
            SetWindowTextW(self.edit_hwnd, empty.as_ptr());
            self.resize_and_center();
            ShowWindow(self.hwnd, SW_SHOW);
            SetForegroundWindow(self.hwnd);
            SetFocus(self.edit_hwnd);
            SendMessageW(self.edit_hwnd, EM_SETSEL, 0, -1);
            InvalidateRect(self.hwnd, ptr::null(), 0);
        }
    }

    fn hide_launcher(&self) {
        unsafe {
            ShowWindow(self.hwnd, SW_HIDE);
        }
        win_exec::trim_working_set();
    }

    fn launch_selected(&mut self) {
        let Some(entry) = self.results.get(self.selected).cloned() else {
            return;
        };
        if entry.kind != EntryKind::Calc {
            let count = self.usage.entry(entry.id.clone()).or_insert(0);
            *count = count.saturating_add(1);
            index::save_usage(&self.usage);
        }
        self.hide_launcher();
        match win_exec::execute_target(&entry.target) {
            ExecOutcome::Done => {}
            ExecOutcome::ReloadIndex => {
                self.entries = index::build_index();
                self.refresh_results();
                win_exec::trim_working_set();
            }
            ExecOutcome::ExitApp => unsafe {
                DestroyWindow(self.hwnd);
            },
        }
    }

    fn move_selection(&mut self, delta: isize) {
        if self.results.is_empty() {
            return;
        }
        let len = self.results.len() as isize;
        let next = (self.selected as isize + delta).rem_euclid(len) as usize;
        self.selected = next;
        unsafe {
            InvalidateRect(self.hwnd, ptr::null(), 0);
        }
    }
}

pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        // Single-instance mutex
        let mutex_name = to_wide("Global\\MLanuch_SingleInstance_Mutex");
        let mutex = CreateMutexW(ptr::null(), 0, mutex_name.as_ptr());
        if !mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(mutex);
            return;
        }

        let hinstance = GetModuleHandleW(ptr::null());
        let class_name = to_wide("MLanuchWindowClass");

        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: LoadIconW(ptr::null_mut(), IDI_APPLICATION),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            hbrBackground: ptr::null_mut(),
            lpszMenuName: ptr::null(),
            lpszClassName: class_name.as_ptr(),
        };
        RegisterClassW(&wc);

        let state = Box::new(AppState::new());
        let state_ptr = Box::into_raw(state);

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            to_wide("MLanuch").as_ptr(),
            WS_POPUP,
            0,
            0,
            WIN_WIDTH,
            (*state_ptr).desired_height(),
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            state_ptr as *const _,
        );
        if hwnd.is_null() {
            drop(Box::from_raw(state_ptr));
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
            return;
        }

        (*state_ptr).hwnd = hwnd;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        // Windows 11 rounded corners
        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corner as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );

        // Create fonts & brush
        (*state_ptr).font_input = make_font(-22, FW_NORMAL as i32);
        (*state_ptr).font_title = make_font(-16, FW_SEMIBOLD as i32);
        (*state_ptr).font_sub = make_font(-13, FW_NORMAL as i32);
        (*state_ptr).font_badge = make_font(-11, FW_SEMIBOLD as i32);
        (*state_ptr).brush_input = CreateSolidBrush(COL_INPUT_BG);

        // Native Win32 Edit control for seamless Chinese IME support
        let edit_hwnd = CreateWindowExW(
            0,
            to_wide("EDIT").as_ptr(),
            ptr::null(),
            WS_CHILD | WS_VISIBLE | ES_LEFT | ES_AUTOHSCROLL,
            18,
            14,
            WIN_WIDTH - 36,
            30,
            hwnd,
            EDIT_ID as _,
            hinstance,
            ptr::null(),
        );
        (*state_ptr).edit_hwnd = edit_hwnd;
        SendMessageW(edit_hwnd, WM_SETFONT, (*state_ptr).font_input as WPARAM, 1);

        // Subclass EDIT to capture Enter / Esc / Up / Down
        let prev = SetWindowLongPtrW(edit_hwnd, GWLP_WNDPROC, edit_proc as usize as isize);
        (*state_ptr).orig_edit_proc = Some(std::mem::transmute::<isize, WndProcFn>(prev));
        SetWindowLongPtrW(edit_hwnd, GWLP_USERDATA, state_ptr as isize);

        // Register global hotkey: Alt + Space
        RegisterHotKey(hwnd, HOTKEY_ID, MOD_ALT | MOD_NOREPEAT, 0x20);

        // Add system tray icon
        add_tray_icon(hwnd);

        // Show once on first launch so user knows it's ready
        (*state_ptr).show_launcher();
        UpdateWindow(hwnd);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        UnregisterHotKey(hwnd, HOTKEY_ID);
        remove_tray_icon(hwnd);

        let state = Box::from_raw(state_ptr);
        DeleteObject(state.font_input as _);
        DeleteObject(state.font_title as _);
        DeleteObject(state.font_sub as _);
        DeleteObject(state.font_badge as _);
        DeleteObject(state.brush_input as _);

        if !mutex.is_null() {
            CloseHandle(mutex);
        }
    }
}

unsafe fn make_font(height: i32, weight: i32) -> HFONT {
    let face = to_wide("Segoe UI");
    CreateFontW(
        height,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        OUT_DEFAULT_PRECIS as u32,
        CLIP_DEFAULT_PRECIS as u32,
        CLEARTYPE_QUALITY as u32,
        (DEFAULT_PITCH | FF_DONTCARE) as u32,
        face.as_ptr(),
    )
}

unsafe fn add_tray_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAYICON;
    nid.hIcon = LoadIconW(ptr::null_mut(), IDI_APPLICATION);
    let tip = to_wide("MLanuch (Alt + Space)");
    let copy_len = tip.len().min(nid.szTip.len());
    nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);
    Shell_NotifyIconW(NIM_ADD, &nid);
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = 1;
    Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe fn show_tray_menu(hwnd: HWND) {
    let hmenu = CreatePopupMenu();
    if hmenu.is_null() {
        return;
    }
    AppendMenuW(hmenu, MF_STRING, TRAY_CMD_SHOW, to_wide("显示 MLanuch (Alt+Space)").as_ptr());
    AppendMenuW(hmenu, MF_STRING, TRAY_CMD_RELOAD, to_wide("刷新软件索引").as_ptr());
    AppendMenuW(hmenu, MF_STRING, TRAY_CMD_EXIT, to_wide("退出").as_ptr());

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    TrackPopupMenu(hmenu, TPM_LEFTALIGN | TPM_BOTTOMALIGN, pt.x, pt.y, 0, hwnd, ptr::null());
    DestroyMenu(hmenu);
}

unsafe fn read_edit_text(edit: HWND) -> String {
    let len = GetWindowTextLengthW(edit);
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let copied = GetWindowTextW(edit, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..copied as usize])
}

unsafe extern "system" fn edit_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;
    if !ptr.is_null() {
        let state = &mut *ptr;
        if msg == WM_KEYDOWN {
            let vk = wparam as u16;
            if vk == VK_ESCAPE {
                state.hide_launcher();
                return 0;
            } else if vk == VK_RETURN {
                state.launch_selected();
                return 0;
            } else if vk == VK_DOWN || vk == VK_TAB {
                state.move_selection(1);
                return 0;
            } else if vk == VK_UP {
                state.move_selection(-1);
                return 0;
            }
        }
        if let Some(orig) = state.orig_edit_proc {
            return CallWindowProcW(Some(orig), hwnd, msg, wparam, lparam);
        }
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;

    match msg {
        WM_HOTKEY if wparam as i32 == HOTKEY_ID && !ptr.is_null() => {
            let state = &mut *ptr;
            if IsWindowVisible(hwnd) != 0 {
                state.hide_launcher();
            } else {
                state.show_launcher();
            }
            return 0;
        }
        WM_ACTIVATE if !ptr.is_null() => {
            let active = (wparam & 0xFFFF) as u32;
            if active == WA_INACTIVE {
                (*ptr).hide_launcher();
            }
            return 0;
        }
        WM_CTLCOLOREDIT if !ptr.is_null() => {
            let hdc = wparam as _;
            SetTextColor(hdc, COL_TEXT);
            SetBkColor(hdc, COL_INPUT_BG);
            return (*ptr).brush_input as LRESULT;
        }
        WM_COMMAND if !ptr.is_null() => {
            let id = wparam & 0xFFFF;
            let code = ((wparam >> 16) & 0xFFFF) as u16;
            let state = &mut *ptr;
            if id == EDIT_ID && code == EN_CHANGE {
                state.query = read_edit_text(state.edit_hwnd);
                state.selected = 0;
                state.refresh_results();
                state.resize_and_center();
                InvalidateRect(hwnd, ptr::null(), 0);
                return 0;
            } else if id == TRAY_CMD_SHOW {
                state.show_launcher();
                return 0;
            } else if id == TRAY_CMD_RELOAD {
                state.entries = index::build_index();
                state.refresh_results();
                win_exec::trim_working_set();
                return 0;
            } else if id == TRAY_CMD_EXIT {
                DestroyWindow(hwnd);
                return 0;
            }
        }
        WM_MOUSEMOVE if !ptr.is_null() => {
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let state = &mut *ptr;
            let new_hover = if y >= INPUT_BAR_H {
                let row = ((y - INPUT_BAR_H) / ROW_H) as usize;
                if row < state.results.len() {
                    Some(row)
                } else {
                    None
                }
            } else {
                None
            };
            if new_hover != state.hovered {
                state.hovered = new_hover;
                InvalidateRect(hwnd, ptr::null(), 0);
            }
            return 0;
        }
        WM_LBUTTONDOWN if !ptr.is_null() => {
            let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
            let state = &mut *ptr;
            if y >= INPUT_BAR_H {
                let row = ((y - INPUT_BAR_H) / ROW_H) as usize;
                if row < state.results.len() {
                    state.selected = row;
                    state.launch_selected();
                }
            }
            return 0;
        }
        WM_TRAYICON if !ptr.is_null() => {
            let ev = (lparam & 0xFFFF) as u32;
            if ev == WM_RBUTTONUP {
                show_tray_menu(hwnd);
            } else if ev == WM_LBUTTONDBLCLK || ev == WM_LBUTTONDOWN {
                (*ptr).show_launcher();
            }
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_PAINT if !ptr.is_null() => {
            paint_window(hwnd, &*ptr);
            return 0;
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn paint_window(hwnd: HWND, state: &AppState) {
    let mut ps: PAINTSTRUCT = std::mem::zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc: RECT = std::mem::zeroed();
    GetClientRect(hwnd, &mut rc);

    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;

    // Double-buffered GDI paint for zero flicker
    let mem_dc = CreateCompatibleDC(hdc);
    let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem_dc, mem_bmp as _);

    // Background
    let bg_brush = CreateSolidBrush(COL_BG);
    FillRect(mem_dc, &rc, bg_brush);
    DeleteObject(bg_brush as _);

    // Input bar background
    let input_rc = RECT {
        left: 0,
        top: 0,
        right: w,
        bottom: INPUT_BAR_H,
    };
    FillRect(mem_dc, &input_rc, state.brush_input);

    // Divider line
    let div_rc = RECT {
        left: 0,
        top: INPUT_BAR_H - 1,
        right: w,
        bottom: INPUT_BAR_H,
    };
    let border_brush = CreateSolidBrush(COL_BORDER);
    FillRect(mem_dc, &div_rc, border_brush);

    SetBkMode(mem_dc, TRANSPARENT as i32);

    if state.results.is_empty() {
        SelectObject(mem_dc, state.font_sub as _);
        SetTextColor(mem_dc, COL_SUBTEXT);
        let mut msg_rc = RECT {
            left: 20,
            top: INPUT_BAR_H,
            right: w - 20,
            bottom: INPUT_BAR_H + ROW_H,
        };
        let empty_msg = to_wide("没有匹配项（输入 =1+1 可计算，输入 reload 刷新索引）");
        DrawTextW(
            mem_dc,
            empty_msg.as_ptr(),
            -1,
            &mut msg_rc,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
    } else {
        for (i, entry) in state.results.iter().enumerate() {
            let top = INPUT_BAR_H + (i as i32) * ROW_H;
            let row_rc = RECT {
                left: 8,
                top: top + 3,
                right: w - 8,
                bottom: top + ROW_H - 3,
            };

            if i == state.selected || state.hovered == Some(i) {
                let col = if i == state.selected {
                    COL_SEL_BG
                } else {
                    COL_HOVER_BG
                };
                let brush = CreateSolidBrush(col);
                let pen = CreatePen(PS_SOLID as i32, 1, col);
                let old_b = SelectObject(mem_dc, brush as _);
                let old_p = SelectObject(mem_dc, pen as _);
                RoundRect(
                    mem_dc,
                    row_rc.left,
                    row_rc.top,
                    row_rc.right,
                    row_rc.bottom,
                    10,
                    10,
                );
                SelectObject(mem_dc, old_b);
                SelectObject(mem_dc, old_p);
                DeleteObject(brush as _);
                DeleteObject(pen as _);
            }

            // Kind badge pill
            let badge_col = match entry.kind {
                EntryKind::App => COL_BADGE_APP,
                EntryKind::Setting => COL_BADGE_SET,
                EntryKind::Action => COL_BADGE_CMD,
                EntryKind::Calc => COL_BADGE_CALC,
            };
            let badge_brush = CreateSolidBrush(badge_col);
            let badge_pen = CreatePen(PS_SOLID as i32, 1, badge_col);
            let old_b = SelectObject(mem_dc, badge_brush as _);
            let old_p = SelectObject(mem_dc, badge_pen as _);
            RoundRect(mem_dc, 18, top + 14, 60, top + 34, 8, 8);
            SelectObject(mem_dc, old_b);
            SelectObject(mem_dc, old_p);
            DeleteObject(badge_brush as _);
            DeleteObject(badge_pen as _);

            SelectObject(mem_dc, state.font_badge as _);
            SetTextColor(mem_dc, 0x00181818);
            let mut badge_rc = RECT {
                left: 18,
                top: top + 14,
                right: 60,
                bottom: top + 34,
            };
            let badge_txt = to_wide(entry.kind.badge());
            DrawTextW(
                mem_dc,
                badge_txt.as_ptr(),
                -1,
                &mut badge_rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );

            // Title
            SelectObject(mem_dc, state.font_title as _);
            SetTextColor(mem_dc, COL_TEXT);
            let mut title_rc = RECT {
                left: 72,
                top: top + 5,
                right: w - 90,
                bottom: top + 27,
            };
            let title_w = to_wide(&entry.title);
            DrawTextW(
                mem_dc,
                title_w.as_ptr(),
                -1,
                &mut title_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );

            // Subtitle
            SelectObject(mem_dc, state.font_sub as _);
            SetTextColor(mem_dc, COL_SUBTEXT);
            let mut sub_rc = RECT {
                left: 72,
                top: top + 25,
                right: w - 20,
                bottom: top + 43,
            };
            let sub_w = to_wide(&entry.subtitle);
            DrawTextW(
                mem_dc,
                sub_w.as_ptr(),
                -1,
                &mut sub_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );

            // Enter hint on selected row
            if i == state.selected {
                let mut hint_rc = RECT {
                    left: w - 85,
                    top: top + 8,
                    right: w - 18,
                    bottom: top + 30,
                };
                let hint_w = to_wide("Enter ↵");
                DrawTextW(
                    mem_dc,
                    hint_w.as_ptr(),
                    -1,
                    &mut hint_rc,
                    DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
                );
            }
        }
    }

    // Outer 1px border
    let top_b = RECT { left: 0, top: 0, right: w, bottom: 1 };
    let bot_b = RECT { left: 0, top: h - 1, right: w, bottom: h };
    let lft_b = RECT { left: 0, top: 0, right: 1, bottom: h };
    let rgt_b = RECT { left: w - 1, top: 0, right: w, bottom: h };
    FillRect(mem_dc, &top_b, border_brush);
    FillRect(mem_dc, &bot_b, border_brush);
    FillRect(mem_dc, &lft_b, border_brush);
    FillRect(mem_dc, &rgt_b, border_brush);
    DeleteObject(border_brush as _);

    BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
    SelectObject(mem_dc, old_bmp);
    DeleteObject(mem_bmp as _);
    DeleteDC(mem_dc);
    EndPaint(hwnd, &ps);
}
