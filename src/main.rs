#![windows_subsystem = "windows"]

use std::mem::size_of;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

static mut HOOK_HANDLE: HHOOK = 0;
static mut SHIFT_DOWN: bool = false;

unsafe extern "system" fn hook_callback(n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if n_code == HC_ACTION as i32 {
        let kb = &*(l_param as *const KBDLLHOOKSTRUCT);
        let vk = kb.vkCode as u16;
        let is_down = (w_param as u32 == WM_KEYDOWN) || (w_param as u32 == WM_SYSKEYDOWN);
        let is_up = (w_param as u32 == WM_KEYUP) || (w_param as u32 == WM_SYSKEYUP);

        if vk == VK_LSHIFT || vk == VK_RSHIFT || vk == VK_SHIFT {
            if is_down {
                SHIFT_DOWN = true;
            }
            if is_up {
                SHIFT_DOWN = false;
            }
        }

        if vk == VK_SPACE && is_down && SHIFT_DOWN {
            // 막기 및 변환
            if (kb.flags & LLKHF_INJECTED) == 0 {
                // 한/영 키(VK_HANGUL) 입력 이벤트 합성
                let inputs = [
                    INPUT {
                        r#type: INPUT_KEYBOARD,
                        Anonymous: INPUT_0 {
                            ki: KEYBDINPUT {
                                wVk: VK_HANGUL,
                                wScan: 0,
                                dwFlags: 0,
                                time: 0,
                                dwExtraInfo: 0,
                            },
                        },
                    },
                    INPUT {
                        r#type: INPUT_KEYBOARD,
                        Anonymous: INPUT_0 {
                            ki: KEYBDINPUT {
                                wVk: VK_HANGUL,
                                wScan: 0,
                                dwFlags: KEYEVENTF_KEYUP,
                                time: 0,
                                dwExtraInfo: 0,
                            },
                        },
                    },
                ];
                SendInput(2, inputs.as_ptr(), size_of::<INPUT>() as i32);

                // 원래 스페이스바 입력을 차단
                return 1;
            }
        }
    }
    CallNextHookEx(HOOK_HANDLE, n_code, w_param, l_param)
}

const WM_USER_TRAY: u32 = WM_USER + 1;

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_USER_TRAY => {
            let event = lparam as u32;
            if event == WM_RBUTTONUP || event == WM_LBUTTONDBLCLK {
                PostQuitMessage(0);
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());

        let class_name = windows_sys::w!("WinHanShiftTray");
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(window_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: 0 as HICON,
            hCursor: 0 as HCURSOR,
            hbrBackground: 0 as HBRUSH,
            lpszMenuName: std::ptr::null(),
            lpszClassName: class_name,
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            0,
            class_name,
            windows_sys::w!("WinHanShift Hidden Window"),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            0 as HMENU,
            instance,
            std::ptr::null(),
        );

        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_USER_TRAY;
        nid.hIcon = LoadIconW(0 as HINSTANCE, IDI_APPLICATION);

        let tip_str = "Shift+Space 한/영 전환 준비완료\0";
        let tip_utf16: Vec<u16> = tip_str.encode_utf16().collect();
        for (i, &c) in tip_utf16.iter().enumerate().take(127) {
            nid.szTip[i] = c;
        }

        Shell_NotifyIconW(NIM_ADD, &nid);

        HOOK_HANDLE = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_callback), instance, 0);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0 as HWND, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        UnhookWindowsHookEx(HOOK_HANDLE);
        Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}
