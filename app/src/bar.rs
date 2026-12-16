//! The title bar, drawn with GDI into the top strip of the window's own client area (the page sits below it).
//! Its buttons answer hit tests as real caption buttons, so Windows 11 shows snap layouts on maximize.

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleBitmap, CreateCompatibleDC,
    CreateFontW, CreateSolidBrush, DEFAULT_CHARSET, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject,
    DrawTextW, EndPaint, FW_NORMAL, FillRect, GetTextExtentPoint32W, GetTextFaceW, HDC, HFONT, InvalidateRect,
    OUT_DEFAULT_PRECIS, PAINTSTRUCT, SRCCOPY, ScreenToClient, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    DI_NORMAL, DestroyIcon, DrawIconEx, GetClientRect, HICON, HTCAPTION, HTCLIENT, HTCLOSE, HTMAXBUTTON, HTMINBUTTON,
    IMAGE_ICON, IsZoomed, LR_DEFAULTCOLOR, LoadImageW, PostMessageW, SC_CLOSE, SC_MAXIMIZE, SC_MINIMIZE, SC_RESTORE,
    WM_APP, WM_ERASEBKGND, WM_NCACTIVATE, WM_NCDESTROY, WM_NCHITTEST, WM_NCLBUTTONDBLCLK, WM_NCLBUTTONDOWN,
    WM_NCLBUTTONUP, WM_NCMOUSELEAVE, WM_NCMOUSEMOVE, WM_PAINT, WM_SIZE, WM_SYSCOMMAND,
};
use windows::core::{PCWSTR, w};

pub const HEIGHT: f64 = 32.0;
const BUTTON_WIDTH: f64 = 46.0;
const ICON: f64 = 16.0;
const GAP: f64 = 8.0;
const TITLE_SIZE: f64 = 12.0;
const GLYPH_SIZE: f64 = 10.0;
const APP_ICON_ID: u16 = 32512;

const BACKGROUND: COLORREF = rgb(3, 3, 3);
const TEXT: COLORREF = rgb(205, 205, 205);
const TEXT_INACTIVE: COLORREF = rgb(120, 120, 120);
const HOVER: COLORREF = rgb(23, 23, 23);
const PRESS: COLORREF = rgb(15, 15, 15);
const CLOSE_HOVER: COLORREF = rgb(196, 43, 28);
const CLOSE_PRESS: COLORREF = rgb(178, 40, 27);
const CLOSE_GLYPH: COLORREF = rgb(255, 255, 255);
// YouTube Music's own header line: white at 15% over its black.
const LINE: COLORREF = rgb(41, 41, 41);

const WM_SET_LINE: u32 = WM_APP + 1;

const fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(r as u32 | (g as u32) << 8 | (b as u32) << 16)
}

#[derive(Clone, Copy, PartialEq)]
enum Button {
    Minimize,
    Maximize,
    Close,
}

impl Button {
    const ALL: [Button; 3] = [Button::Minimize, Button::Maximize, Button::Close];

    fn hit(self) -> u32 {
        match self {
            Button::Minimize => HTMINBUTTON,
            Button::Maximize => HTMAXBUTTON,
            Button::Close => HTCLOSE,
        }
    }

    fn from_hit(hit: u32) -> Option<Button> {
        Button::ALL.into_iter().find(|b| b.hit() == hit)
    }
}

/// Fonts and icon for one DPI; rebuilt when the window moves to a screen with other scaling.
struct Resources {
    dpi: u32,
    title: HFONT,
    glyphs: HFONT,
    icon: HICON,
}

impl Resources {
    unsafe fn new(dpi: u32) -> Self {
        let px = |v: f64| scale(v, dpi);
        let font = |size: f64, face: PCWSTR| unsafe {
            CreateFontW(
                -px(size),
                0,
                0,
                0,
                FW_NORMAL.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                face,
            )
        };
        let glyphs = match font(GLYPH_SIZE, w!("Segoe Fluent Icons")) {
            f if unsafe { has_face(f, "Segoe Fluent Icons") } => f,
            f => {
                let _ = unsafe { DeleteObject(f.into()) };
                font(GLYPH_SIZE, w!("Segoe MDL2 Assets"))
            }
        };
        let icon = unsafe {
            GetModuleHandleW(None)
                .and_then(|module| {
                    LoadImageW(
                        Some(module.into()),
                        PCWSTR(APP_ICON_ID as usize as *const u16),
                        IMAGE_ICON,
                        px(ICON),
                        px(ICON),
                        LR_DEFAULTCOLOR,
                    )
                })
                .map(|h| HICON(h.0))
                .unwrap_or_default()
        };
        Resources {
            dpi,
            title: font(TITLE_SIZE, w!("Segoe UI")),
            glyphs,
            icon,
        }
    }
}

impl Drop for Resources {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.title.into());
            let _ = DeleteObject(self.glyphs.into());
            if !self.icon.is_invalid() {
                let _ = DestroyIcon(self.icon);
            }
        }
    }
}

unsafe fn has_face(font: HFONT, name: &str) -> bool {
    unsafe {
        let dc = CreateCompatibleDC(None);
        let old = SelectObject(dc, font.into());
        let mut face = [0u16; 64];
        let n = GetTextFaceW(dc, Some(&mut face)).max(1) as usize - 1;
        SelectObject(dc, old);
        let _ = DeleteDC(dc);
        String::from_utf16_lossy(&face[..n]) == name
    }
}

struct Bar {
    title: Vec<u16>,
    hover: Option<Button>,
    pressed: Option<Button>,
    active: bool,
    line: bool,
    resources: Option<Resources>,
}

pub fn attach(hwnd: HWND, title: &str) {
    let bar = Box::new(Bar {
        title: title.encode_utf16().collect(),
        hover: None,
        pressed: None,
        active: true,
        line: true,
        resources: None,
    });
    unsafe {
        let _ = SetWindowSubclass(hwnd, Some(proc), 1, Box::into_raw(bar) as usize);
    }
}

/// Shows or hides the line under the bar; safe to call from any thread.
pub fn set_line(hwnd: HWND, on: bool) {
    unsafe {
        let _ = PostMessageW(Some(hwnd), WM_SET_LINE, WPARAM(on as usize), LPARAM(0));
    }
}

fn scale(v: f64, dpi: u32) -> i32 {
    (v * dpi as f64 / 96.0).round() as i32
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _: usize, data: usize) -> LRESULT {
    let bar = unsafe { &mut *(data as *mut Bar) };
    match msg {
        WM_NCHITTEST => {
            let hit = unsafe { DefSubclassProc(hwnd, msg, wp, lp) };
            if hit.0 as u32 != HTCLIENT {
                return hit;
            }
            let mut p = POINT {
                x: (lp.0 & 0xffff) as i16 as i32,
                y: ((lp.0 >> 16) & 0xffff) as i16 as i32,
            };
            let _ = unsafe { ScreenToClient(hwnd, &mut p) };
            return LRESULT(bar.hit(hwnd, p) as isize);
        }
        WM_NCMOUSEMOVE => {
            bar.set_hover(hwnd, Button::from_hit(wp.0 as u32));
            let mut track = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE | TME_NONCLIENT,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = unsafe { TrackMouseEvent(&mut track) };
        }
        WM_NCMOUSELEAVE => {
            bar.pressed = None;
            bar.set_hover(hwnd, None);
        }
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if Button::from_hit(wp.0 as u32).is_some() => {
            bar.pressed = Button::from_hit(wp.0 as u32);
            bar.redraw(hwnd);
            return LRESULT(0);
        }
        WM_NCLBUTTONUP if Button::from_hit(wp.0 as u32).is_some() => {
            let button = Button::from_hit(wp.0 as u32);
            if bar.pressed == button {
                let command = match button {
                    Some(Button::Minimize) => SC_MINIMIZE,
                    Some(Button::Maximize) if unsafe { IsZoomed(hwnd) }.as_bool() => SC_RESTORE,
                    Some(Button::Maximize) => SC_MAXIMIZE,
                    _ => SC_CLOSE,
                };
                let _ = unsafe { PostMessageW(Some(hwnd), WM_SYSCOMMAND, WPARAM(command as usize), LPARAM(0)) };
            }
            bar.pressed = None;
            bar.redraw(hwnd);
            return LRESULT(0);
        }
        WM_NCACTIVATE => {
            bar.active = wp.0 != 0;
            bar.redraw(hwnd);
        }
        WM_SIZE => bar.redraw(hwnd),
        WM_SET_LINE => {
            bar.line = wp.0 != 0;
            bar.redraw(hwnd);
            return LRESULT(0);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_PAINT => {
            unsafe { bar.paint(hwnd) };
            return LRESULT(0);
        }
        WM_NCDESTROY => unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(proc), 1);
            drop(Box::from_raw(data as *mut Bar));
        },
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, wp, lp) }
}

impl Bar {
    fn dpi(hwnd: HWND) -> u32 {
        unsafe { GetDpiForWindow(hwnd) }.max(96)
    }

    fn width(hwnd: HWND) -> i32 {
        let mut r = RECT::default();
        let _ = unsafe { GetClientRect(hwnd, &mut r) };
        r.right
    }

    fn button_rect(button: Button, width: i32, dpi: u32) -> RECT {
        let w = scale(BUTTON_WIDTH, dpi);
        let right = width - w * (2 - button as i32);
        RECT {
            left: right - w,
            top: 0,
            right,
            bottom: scale(HEIGHT, dpi),
        }
    }

    fn hit(&self, hwnd: HWND, p: POINT) -> u32 {
        let (dpi, width) = (Self::dpi(hwnd), Self::width(hwnd));
        if p.y < 0 || p.y >= scale(HEIGHT, dpi) {
            return HTCLIENT;
        }
        Button::ALL
            .into_iter()
            .find(|&b| {
                let r = Self::button_rect(b, width, dpi);
                p.x >= r.left && p.x < r.right
            })
            .map_or(HTCAPTION, Button::hit)
    }

    fn set_hover(&mut self, hwnd: HWND, hover: Option<Button>) {
        if self.hover != hover {
            self.hover = hover;
            self.redraw(hwnd);
        }
    }

    fn redraw(&self, hwnd: HWND) {
        let r = RECT {
            left: 0,
            top: 0,
            right: Self::width(hwnd),
            bottom: scale(HEIGHT, Self::dpi(hwnd)),
        };
        let _ = unsafe { InvalidateRect(Some(hwnd), Some(&r), false) };
    }

    /// Draws off-screen, then copies in one step, so resizing never flickers.
    unsafe fn paint(&mut self, hwnd: HWND) {
        let dpi = Self::dpi(hwnd);
        if self.resources.as_ref().is_none_or(|r| r.dpi != dpi) {
            self.resources = Some(unsafe { Resources::new(dpi) });
        }
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(hwnd, &mut ps);
            let mut client = RECT::default();
            let _ = GetClientRect(hwnd, &mut client);
            let (width, height) = (client.right, scale(HEIGHT, dpi).min(client.bottom));

            let mem = CreateCompatibleDC(Some(dc));
            let bitmap = CreateCompatibleBitmap(dc, width, height);
            let old = SelectObject(mem, bitmap.into());
            self.draw(mem, width, height, dpi, IsZoomed(hwnd).as_bool());
            let _ = BitBlt(dc, 0, 0, width, height, Some(mem), 0, 0, SRCCOPY);
            SelectObject(mem, old);
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(mem);

            fill(dc, RECT { top: height, ..client }, BACKGROUND);
            let _ = EndPaint(hwnd, &ps);
        }
    }

    unsafe fn draw(&self, dc: HDC, width: i32, height: i32, dpi: u32, maximized: bool) {
        let res = self.resources.as_ref().expect("resources are built before drawing");
        let text = if self.active { TEXT } else { TEXT_INACTIVE };
        unsafe {
            fill(
                dc,
                RECT {
                    left: 0,
                    top: 0,
                    right: width,
                    bottom: height,
                },
                BACKGROUND,
            );
            SetBkMode(dc, TRANSPARENT);

            SelectObject(dc, res.glyphs.into());
            for button in Button::ALL {
                let mut r = Self::button_rect(button, width, dpi);
                let (pressed, hover) = (self.pressed == Some(button), self.hover == Some(button));
                let (back, glyph) = match (button, pressed, hover) {
                    (Button::Close, true, _) => (Some(CLOSE_PRESS), CLOSE_GLYPH),
                    (Button::Close, _, true) => (Some(CLOSE_HOVER), CLOSE_GLYPH),
                    (_, true, _) => (Some(PRESS), text),
                    (_, _, true) => (Some(HOVER), text),
                    _ => (None, text),
                };
                if let Some(back) = back {
                    fill(dc, r, back);
                }
                let symbol = match button {
                    Button::Minimize => '\u{E921}',
                    Button::Maximize if maximized => '\u{E923}',
                    Button::Maximize => '\u{E922}',
                    Button::Close => '\u{E8BB}',
                };
                SetTextColor(dc, glyph);
                let mut s = [0u16; 2];
                DrawTextW(
                    dc,
                    symbol.encode_utf16(&mut s),
                    &mut r,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
            }

            SelectObject(dc, res.title.into());
            let mut size = SIZE::default();
            let _ = GetTextExtentPoint32W(dc, &self.title, &mut size);
            let icon = scale(ICON, dpi);
            let left = (width - (icon + scale(GAP, dpi) + size.cx)) / 2;
            if !res.icon.is_invalid() {
                let _ = DrawIconEx(dc, left, (height - icon) / 2, res.icon, icon, icon, 0, None, DI_NORMAL);
            }
            let mut r = RECT {
                left: left + icon + scale(GAP, dpi),
                top: 0,
                right: width,
                bottom: height,
            };
            SetTextColor(dc, text);
            DrawTextW(dc, &mut self.title.clone(), &mut r, DT_VCENTER | DT_SINGLELINE);

            if self.line {
                fill(
                    dc,
                    RECT {
                        left: 0,
                        top: height - scale(1.0, dpi).max(1),
                        right: width,
                        bottom: height,
                    },
                    LINE,
                );
            }
        }
    }
}

unsafe fn fill(dc: HDC, r: RECT, color: COLORREF) {
    unsafe {
        let brush = CreateSolidBrush(color);
        FillRect(dc, &r, brush);
        let _ = DeleteObject(brush.into());
    }
}
