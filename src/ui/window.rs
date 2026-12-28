use super::canvas::{self, Canvas};
use super::controls::{self, HEIGHT, Target, WIDTH};
use super::{settings, theme, titlebar};
use crate::logic::app::App;
use crate::logic::cheats::{CATALOG, Effect, Patch, Resource};
use std::cell::RefCell;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Graphics::GdiPlus::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;
use windows_sys::w;

#[derive(Default)]
struct View {
    app: App,
    hover: Option<Target>,
    menu: Option<controls::Menu>,
    input: Option<(Resource, String)>,
}

thread_local! {
    static VIEW: RefCell<View> = RefCell::default();
}

pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let mut token = 0;
        let mut input: GdiplusStartupInput = std::mem::zeroed();
        input.GdiplusVersion = 1;
        GdiplusStartup(&mut token, &input, null_mut());

        let instance = GetModuleHandleW(null());
        let class = w!("PvzReplantedTrainer");
        let mut spec: WNDCLASSW = std::mem::zeroed();
        spec.lpfnWndProc = Some(procedure);
        spec.hInstance = instance;
        spec.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        spec.lpszClassName = class;
        RegisterClassW(&spec);

        let window = CreateWindowExW(
            0,
            class,
            w!("PvZ Replanted Trainer"),
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if !window.is_null() {
            let corner = DWMWCP_ROUND;
            DwmSetWindowAttribute(
                window,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                (&raw const corner).cast(),
                size_of_val(&corner) as u32,
            );
            let dpi = GetDpiForWindow(window) as i32;
            let (width, height) = (WIDTH * dpi / 96, HEIGHT * dpi / 96);
            SetWindowPos(
                window,
                null_mut(),
                (GetSystemMetrics(SM_CXSCREEN) - width) / 2,
                (GetSystemMetrics(SM_CYSCREEN) - height) / 2,
                width,
                height,
                SWP_NOZORDER,
            );
            VIEW.with_borrow_mut(|view| view.app.set_lang(settings::load()));
            let module = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
            let icon = LoadIconW(module, 1 as *const u16);
            SendMessageW(window, WM_SETICON, ICON_BIG as usize, icon as isize);
            SendMessageW(window, WM_SETICON, ICON_SMALL as usize, icon as isize);
            ShowWindow(window, SW_SHOW);
            for (id, key) in (0..CATALOG.len()).zip(VK_F1..) {
                let (modifier, key) = match CATALOG[id].effect {
                    Some(Effect::KillZombies) => (MOD_CONTROL, u16::from(b'1')),
                    Some(Effect::SlowZombies) => (MOD_CONTROL, u16::from(b'2')),
                    Some(Effect::Hypnotize) => (MOD_CONTROL, u16::from(b'3')),
                    Some(Effect::RefillMowers) => (MOD_CONTROL, u16::from(b'4')),
                    Some(Effect::HoldWaves) => (MOD_CONTROL, u16::from(b'5')),
                    Some(Effect::NextWave) => (MOD_CONTROL, u16::from(b'6')),
                    Some(Effect::FastBelt) => (MOD_CONTROL, u16::from(b'7')),
                    Some(Effect::PickSeed) => (MOD_CONTROL, u16::from(b'8')),
                    Some(Effect::RevealVases) => (MOD_CONTROL, u16::from(b'9')),
                    Some(Effect::NearWin) => (MOD_CONTROL, u16::from(b'0')),
                    Some(Effect::ZenStock) => (MOD_ALT, u16::from(b'1')),
                    Some(Effect::GrowPlants) => (MOD_ALT, u16::from(b'2')),
                    Some(Effect::ClearLawn) => (MOD_ALT, u16::from(b'3')),
                    Some(Effect::GrowTree) => (MOD_ALT, u16::from(b'4')),
                    Some(Effect::UnlockShop) => (MOD_ALT, u16::from(b'5')),
                    Some(Effect::ImmuneZombies) => (MOD_ALT, u16::from(b'6')),
                    Some(Effect::AutoBattle) => (MOD_ALT, u16::from(b'7')),
                    Some(Effect::Patch(Patch::StinkyAwake)) => (MOD_ALT, u16::from(b'8')),
                    Some(Effect::LootRate) => (MOD_ALT, u16::from(b'9')),
                    Some(Effect::CareAll) => (MOD_ALT, u16::from(b'0')),
                    Some(Effect::FastFire) => (MOD_CONTROL | MOD_SHIFT, u16::from(b'1')),
                    Some(Effect::FastCoins) => (MOD_CONTROL | MOD_SHIFT, u16::from(b'2')),
                    Some(Effect::Patch(Patch::NewPlants)) => (MOD_CONTROL | MOD_SHIFT, u16::from(b'3')),
                    Some(Effect::SunRain) => (MOD_CONTROL | MOD_SHIFT, u16::from(b'5')),
                    Some(Effect::SwapShot) => (MOD_CONTROL | MOD_SHIFT, u16::from(b'6')),
                    Some(Effect::UnlockModes) => (MOD_CONTROL | MOD_SHIFT, u16::from(b'7')),
                    Some(Effect::Patch(Patch::ImmortalMower)) => (
                        windows_sys::Win32::UI::Input::KeyboardAndMouse::MOD_CONTROL
                            | windows_sys::Win32::UI::Input::KeyboardAndMouse::MOD_SHIFT,
                        u16::from(b'4'),
                    ),
                    _ => (0, key),
                };
                RegisterHotKey(window, id as i32, MOD_NOREPEAT | modifier, key.into());
            }
            SetTimer(window, 2, 15, Some(track_drag));
            SetTimer(window, 1, 100, None);

            let mut message: MSG = std::mem::zeroed();
            while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        GdiplusShutdown(token);
    }
}

fn logical(window: HWND, x: i32, y: i32) -> (i32, i32) {
    let dpi = unsafe { GetDpiForWindow(window) }.max(96) as i32;
    (x * 96 / dpi, y * 96 / dpi)
}

fn point(lparam: LPARAM) -> (i32, i32) {
    (lparam as i16 as i32, (lparam >> 16) as i16 as i32)
}

fn target_at(window: HWND, lparam: LPARAM) -> Option<Target> {
    let (x, y) = point(lparam);
    let (x, y) = logical(window, x, y);
    let (menu, modes, page) =
        VIEW.with_borrow(|view| (view.menu, view.app.modes(), view.app.page()));
    titlebar::hit(x, y).or_else(|| controls::hit(x, y, menu, modes, page))
}

fn redraw(window: HWND) {
    unsafe {
        InvalidateRect(window, null(), 0);
    }
}

fn set_hover(window: HWND, hover: Option<Target>) {
    let changed = VIEW.with_borrow_mut(|view| std::mem::replace(&mut view.hover, hover) != hover);
    if changed {
        redraw(window);
    }
}

fn toggle(window: HWND, index: usize) {
    VIEW.with_borrow_mut(|view| view.app.toggle(index));
    redraw(window);
}

unsafe extern "system" fn track_drag(_: HWND, _: u32, _: usize, _: u32) {
    let down = unsafe { GetAsyncKeyState(VK_RBUTTON.into()) } < 0;
    let middle = unsafe { GetAsyncKeyState(VK_MBUTTON.into()) } < 0;
    VIEW.with_borrow_mut(|view| view.app.mouse_buttons(down, middle));
}

fn type_key(window: HWND, code: usize) {
    VIEW.with_borrow_mut(|view| {
        let View { app, input, .. } = view;
        let Some((resource, text)) = input else {
            return;
        };
        match u8::try_from(code).unwrap_or_default() {
            digit @ b'0'..=b'9' if text.len() < 9 => text.push(digit.into()),
            8 => {
                text.pop();
            }
            13 => {
                if let std::result::Result::Ok(typed) = text.parse() {
                    app.enter(*resource, typed);
                }
                *input = None;
            }
            27 => *input = None,
            _ => {}
        }
    });
    redraw(window);
}

fn click(window: HWND, target: Option<Target>) {
    let open = VIEW.with_borrow_mut(|view| {
        view.input = None;
        std::mem::take(&mut view.menu)
    });
    match target {
        Some(Target::Close) => unsafe {
            DestroyWindow(window);
        },
        Some(Target::Minimize) => {
            set_hover(window, None);
            unsafe {
                ShowWindow(window, SW_MINIMIZE);
            }
        }
        Some(Target::Picker(menu)) => {
            VIEW.with_borrow_mut(|view| view.menu = (open != Some(menu)).then_some(menu))
        }
        Some(Target::Choice(index)) => VIEW.with_borrow_mut(|view| match open {
            Some(controls::Menu::Zombie) => view.app.choose_zombie(index),
            Some(controls::Menu::Damage) => view.app.choose_damage(index),
            Some(controls::Menu::Amount(resource)) => view.app.choose_mode(resource, index),
            Some(controls::Menu::Multiplier) => view.app.choose_multiplier(index),
            Some(controls::Menu::FireRate) => view.app.choose_fire(index),
            Some(controls::Menu::Seed) => view.app.choose_seed(index),
            Some(controls::Menu::Loot) => view.app.choose_loot(index),
            Some(controls::Menu::Rain) => view.app.choose_rain(index),
            Some(controls::Menu::Shot) => view.app.choose_shot(index),
            _ => view.app.choose(index),
        }),
        Some(Target::Tab(page)) => VIEW.with_borrow_mut(|view| view.app.set_page(page)),
        Some(Target::Language) => VIEW.with_borrow_mut(|view| {
            let lang = view.app.lang().next();
            view.app.set_lang(lang);
            settings::save(lang);
        }),
        Some(Target::Win) if open.is_none() => VIEW.with_borrow_mut(|view| view.app.win()),
        Some(Target::Row(index)) if open.is_none() => toggle(window, index),
        Some(Target::Input(resource)) if open.is_none() => {
            VIEW.with_borrow_mut(|view| view.input = Some((resource, String::new())))
        }
        _ => {}
    }
    redraw(window);
}

unsafe fn paint(window: HWND) {
    unsafe {
        let mut info: PAINTSTRUCT = std::mem::zeroed();
        let screen = BeginPaint(window, &mut info);
        let mut client: RECT = std::mem::zeroed();
        GetClientRect(window, &mut client);
        let buffer = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, client.right, client.bottom);
        let previous = SelectObject(buffer, bitmap);

        let canvas = Canvas { hdc: buffer, dpi: GetDpiForWindow(window) };
        let theme = theme::current();
        canvas.fill(canvas::Area::new(0, 0, WIDTH, HEIGHT), theme.background);
        VIEW.with_borrow(|view| {
            let input = view.input.as_ref();
            controls::draw(&canvas, theme, &view.app, view.hover, view.menu, input);
            titlebar::draw(&canvas, theme.accent, view.app.lang(), view.hover);
        });

        BitBlt(screen, 0, 0, client.right, client.bottom, buffer, 0, 0, SRCCOPY);
        SelectObject(buffer, previous);
        DeleteObject(bitmap);
        DeleteDC(buffer);
        EndPaint(window, &info);
    }
}

unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe {
        match message {
            WM_PAINT => paint(window),
            WM_ERASEBKGND => return 1,
            WM_NCHITTEST => {
                let (x, y) = point(lparam);
                let mut origin = POINT { x, y };
                ScreenToClient(window, &mut origin);
                let (x, y) = logical(window, origin.x, origin.y);
                let drag = y < titlebar::HEIGHT && titlebar::hit(x, y).is_none();
                return if drag { HTCAPTION } else { HTCLIENT } as LRESULT;
            }
            WM_MOUSEMOVE => {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: window,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut track);
                set_hover(window, target_at(window, lparam));
            }
            WM_MOUSELEAVE => set_hover(window, None),
            WM_LBUTTONUP => click(window, target_at(window, lparam)),
            WM_HOTKEY => toggle(window, wparam),
            WM_CHAR => type_key(window, wparam),
            WM_KILLFOCUS => {
                VIEW.with_borrow_mut(|view| view.input = None);
                redraw(window);
            }
            WM_SETTINGCHANGE => redraw(window),
            WM_TIMER => {
                if VIEW.with_borrow_mut(|view| view.app.refresh()) {
                    redraw(window);
                }
            }
            WM_DPICHANGED => {
                let area = *(lparam as *const RECT);
                SetWindowPos(
                    window,
                    null_mut(),
                    area.left,
                    area.top,
                    area.right - area.left,
                    area.bottom - area.top,
                    SWP_NOZORDER,
                );
            }
            WM_DESTROY => {
                VIEW.with_borrow_mut(|view| view.app.shutdown());
                PostQuitMessage(0);
            }
            _ => return DefWindowProcW(window, message, wparam, lparam),
        }
        0
    }
}