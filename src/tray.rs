use eframe::egui;
use std::sync::{
    atomic::{AtomicBool, AtomicIsize, Ordering},
    Arc, OnceLock,
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Shell::{
            Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
            NOTIFYICONDATAW,
        },
        WindowsAndMessaging::{
            AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
            DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW, LoadImageW,
            PostMessageW, PostQuitMessage, RegisterClassW, SetForegroundWindow, TrackPopupMenu,
            TranslateMessage, IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTSIZE, LR_SHARED, MF_STRING,
            MSG, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, WM_APP, WM_CLOSE, WM_DESTROY,
            WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW,
        },
    },
};

const WM_TRAY: u32 = WM_APP + 1;
const WM_TRAY_SHOW: u32 = WM_APP + 2;
const WM_TRAY_HIDE: u32 = WM_APP + 3;
const TRAY_ID: u32 = 1;
const CMD_OPEN: u32 = 1001;
const CMD_EXIT: u32 = 1002;

struct TrayState {
    ctx: egui::Context,
    visible: AtomicBool,
}

static TRAY_STATE: OnceLock<Arc<TrayState>> = OnceLock::new();

pub struct Tray {
    hwnd: Arc<AtomicIsize>,
}

impl Tray {
    pub fn new(ctx: egui::Context) -> Self {
        let state = Arc::new(TrayState {
            ctx,
            visible: AtomicBool::new(false),
        });
        let _ = TRAY_STATE.set(state);
        let hwnd = Arc::new(AtomicIsize::new(0));
        let hwnd_thread = hwnd.clone();
        std::thread::spawn(move || run_tray_loop(hwnd_thread));
        Self { hwnd }
    }

    pub fn hide_to_tray(&self, ctx: &egui::Context) {
        let h = self.hwnd.load(Ordering::Acquire);
        if h != 0 {
            unsafe {
                PostMessageW(h as HWND, WM_TRAY_SHOW, 0, 0);
            }
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        let h = self.hwnd.load(Ordering::Acquire);
        if h != 0 {
            unsafe {
                PostMessageW(h as HWND, WM_CLOSE, 0, 0);
            }
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn load_app_icon() -> windows_sys::Win32::UI::WindowsAndMessaging::HICON {
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let icon = LoadImageW(
            hinst,
            1 as *const u16,
            IMAGE_ICON,
            0,
            0,
            LR_DEFAULTSIZE | LR_SHARED,
        );
        if !icon.is_null() {
            icon
        } else {
            LoadIconW(std::ptr::null_mut(), IDI_APPLICATION)
        }
    }
}

fn make_nid(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_TRAY;
    nid.hIcon = load_app_icon();
    let tip = wide("Tay Cầm Việt");
    let len = tip.len().min(nid.szTip.len());
    nid.szTip[..len].copy_from_slice(&tip[..len]);
    nid
}

fn show_tray_icon(hwnd: HWND) {
    if let Some(state) = TRAY_STATE.get() {
        if !state.visible.swap(true, Ordering::AcqRel) {
            let nid = make_nid(hwnd);
            unsafe {
                Shell_NotifyIconW(NIM_ADD, &nid);
            }
        }
    }
}

fn remove_tray_icon(hwnd: HWND) {
    if let Some(state) = TRAY_STATE.get() {
        if state.visible.swap(false, Ordering::AcqRel) {
            let nid = make_nid(hwnd);
            unsafe {
                Shell_NotifyIconW(NIM_DELETE, &nid);
            }
        }
    }
}

fn restore_window(hwnd: HWND) {
    remove_tray_icon(hwnd);
    if let Some(state) = TRAY_STATE.get() {
        state
            .ctx
            .send_viewport_cmd(egui::ViewportCommand::Visible(true));
        state
            .ctx
            .send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        state.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        state.ctx.request_repaint();
    }
}

fn exit_app(hwnd: HWND) {
    remove_tray_icon(hwnd);
    if let Some(state) = TRAY_STATE.get() {
        state.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        state.ctx.request_repaint();
    }
}

fn show_context_menu(hwnd: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return;
        }
        let open_label = wide("Mở Tay Cầm Việt");
        let exit_label = wide("Thoát");
        AppendMenuW(menu, MF_STRING, CMD_OPEN as usize, open_label.as_ptr());
        AppendMenuW(menu, MF_STRING, CMD_EXIT as usize, exit_label.as_ptr());

        let mut pt: POINT = std::mem::zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
            pt.x,
            pt.y,
            0,
            hwnd,
            std::ptr::null(),
        ) as u32;
        DestroyMenu(menu);

        if cmd == CMD_OPEN {
            restore_window(hwnd);
        } else if cmd == CMD_EXIT {
            exit_app(hwnd);
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TRAY_SHOW => {
            show_tray_icon(hwnd);
            0
        }
        WM_TRAY_HIDE => {
            remove_tray_icon(hwnd);
            0
        }
        WM_TRAY => {
            let event = (lparam & 0xFFFF) as u32;
            match event {
                WM_LBUTTONUP | WM_LBUTTONDBLCLK => restore_window(hwnd),
                WM_RBUTTONUP => show_context_menu(hwnd),
                _ => {}
            }
            0
        }
        WM_CLOSE => {
            remove_tray_icon(hwnd);
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn run_tray_loop(hwnd_slot: Arc<AtomicIsize>) {
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let class_name = wide("TayCamVietTrayWindow");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst,
            lpszClassName: class_name.as_ptr(),
            ..std::mem::zeroed()
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            class_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinst,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }
        hwnd_slot.store(hwnd as isize, Ordering::Release);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
